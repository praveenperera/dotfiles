//! One signed EC2 client per scan instead of a CLI process per region

use std::collections::BTreeSet;
use std::time::SystemTime;

use aws_credential_types::Credentials;
use aws_sigv4::http_request::{sign, SignableBody, SignableRequest, SigningSettings};
use aws_sigv4::sign::v4;
use eyre::{ensure, Result, WrapErr};
use reqwest::{redirect::Policy, Client};
use serde::Deserialize;
use url::form_urlencoded;

use super::{AwsCli, WireInstance};

pub(super) struct Ec2 {
    client: Client,
    credentials: Credentials,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Export {
    access_key_id: String,
    secret_access_key: String,
    session_token: Option<String>,
}

impl Ec2 {
    pub(super) async fn new(cli: &AwsCli) -> Result<Self> {
        let export: Export = cli
            .json(&["configure", "export-credentials", "--format", "process"])
            .await?;
        Ok(Self {
            client: Client::builder().redirect(Policy::none()).build()?,
            credentials: Credentials::new(
                export.access_key_id,
                export.secret_access_key,
                export.session_token,
                None,
                "aws-cli",
            ),
        })
    }

    pub(super) async fn instances(&self, region: &str) -> Result<Vec<WireInstance>> {
        ensure!(
            !region.is_empty()
                && region
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
            "invalid EC2 region"
        );
        let url = format!("https://ec2.{region}.amazonaws.com/");
        let identity = self.credentials.clone().into();
        let mut instances = Vec::new();
        let mut seen = BTreeSet::new();
        let mut next = None;
        loop {
            let body = request_body(next.as_deref());
            let params = v4::SigningParams::builder()
                .identity(&identity)
                .region(region)
                .name("ec2")
                .time(SystemTime::now())
                .settings(SigningSettings::default())
                .build()?
                .into();
            let headers = [("content-type", "application/x-www-form-urlencoded")];
            let request = SignableRequest::new(
                "POST",
                &url,
                headers.into_iter(),
                SignableBody::Bytes(body.as_bytes()),
            )?;
            let (instructions, _) = sign(request, &params)?.into_parts();
            let mut request = self.client.post(&url).body(body);
            for (key, value) in headers.into_iter().chain(instructions.headers()) {
                request = request.header(key, value);
            }
            let response = request.send().await?.error_for_status()?.bytes().await?;
            let page: Page =
                quick_xml::de::from_reader(response.as_ref()).wrap_err("parse EC2 instances")?;
            instances.extend(
                page.reservations
                    .items
                    .into_iter()
                    .flat_map(|r| r.instances.items),
            );
            let Some(token) = page.next_token.filter(|s| !s.is_empty()) else {
                return Ok(instances);
            };
            ensure!(
                seen.insert(token.clone()),
                "EC2 repeated a pagination token"
            );
            next = Some(token);
        }
    }
}

fn request_body(next: Option<&str>) -> String {
    let mut form = form_urlencoded::Serializer::new(String::new());
    form.extend_pairs([
        ("Action", "DescribeInstances"),
        ("Version", "2016-11-15"),
        ("Filter.1.Name", "instance-state-name"),
        ("Filter.1.Value.1", "pending"),
        ("Filter.1.Value.2", "running"),
    ]);
    if let Some(token) = next {
        form.append_pair("NextToken", token);
    }
    form.finish()
}

#[derive(Deserialize)]
struct Page {
    #[serde(rename = "reservationSet")]
    reservations: Items<Reservation>,
    #[serde(rename = "nextToken")]
    next_token: Option<String>,
}

#[derive(Deserialize)]
struct Reservation {
    #[serde(rename = "instancesSet")]
    instances: Items<WireInstance>,
}

#[derive(Debug, Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
pub(super) struct Items<T> {
    #[serde(default, rename = "item")]
    pub(super) items: Vec<T>,
}

#[cfg(test)]
mod tests {
    use super::{request_body, Page};
    use quick_xml::de::from_str;

    #[test]
    fn reads_spot_instance_and_encodes_the_next_page() {
        let page: Page = from_str(
            r#"<DescribeInstancesResponse xmlns="http://ec2.amazonaws.com/doc/2016-11-15/">
          <reservationSet><item><instancesSet><item>
            <instanceId>i-123</instanceId><instanceType>c6i.large</instanceType>
            <launchTime>2026-12-01T01:00:00.000Z</launchTime>
            <placement><availabilityZone>us-east-1b</availabilityZone></placement>
            <instanceLifecycle>spot</instanceLifecycle><platformDetails>Linux/UNIX</platformDetails>
            <tagSet><item><key>Name</key><value>build &amp; test</value></item></tagSet>
          </item></instancesSet></item></reservationSet><nextToken>a+/=</nextToken>
        </DescribeInstancesResponse>"#,
        )
        .unwrap();
        let instance = &page.reservations.items[0].instances.items[0];
        assert_eq!(instance.instance_id, "i-123");
        assert_eq!(instance.instance_lifecycle.as_deref(), Some("spot"));
        assert_eq!(instance.placement.availability_zone, "us-east-1b");
        assert_eq!(instance.tags[0].value, "build & test");
        assert!(request_body(page.next_token.as_deref()).ends_with("&NextToken=a%2B%2F%3D"));
    }

    #[test]
    fn requires_an_explicit_reservation_set() {
        let page: Page =
            from_str("<DescribeInstancesResponse><reservationSet/></DescribeInstancesResponse>")
                .unwrap();
        assert!(page.reservations.items.is_empty());
        assert!(from_str::<Page>("<Response><Errors/></Response>").is_err());
    }
}
