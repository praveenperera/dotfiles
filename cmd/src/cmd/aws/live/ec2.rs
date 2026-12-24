//! One signed EC2 client per scan instead of a CLI process per region

use std::collections::{BTreeMap, BTreeSet};
use std::time::SystemTime;

use aws_credential_types::Credentials;
use aws_sigv4::http_request::{sign, SignableBody, SignableRequest, SigningSettings};
use aws_sigv4::sign::v4;
use eyre::{ensure, Result, WrapErr};
use futures::future::{ready, BoxFuture};
use futures::FutureExt;
use http_body_util::{BodyExt, Full};
use hyper::{body::Bytes, client::conn::http1, Request};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy::connect::HttpConnector;
use rustls::crypto::aws_lc_rs;
use serde::{de::DeserializeOwned, Deserialize};
use tower_service::Service;
use url::form_urlencoded;

use super::{AwsCli, WireInstance, WireRegion};

type Sender = http1::SendRequest<Full<Bytes>>;
type Opening = BoxFuture<'static, Result<Sender>>;

// TLS hints only; DescribeRegions still selects every region we query
pub(super) const DEFAULT_REGIONS: &[&str] = &[
    "ap-south-1",
    "ap-southeast-1",
    "ap-southeast-2",
    "ap-northeast-1",
    "ap-northeast-2",
    "ap-northeast-3",
    "eu-north-1",
    "eu-west-1",
    "eu-west-2",
    "eu-west-3",
    "eu-central-1",
    "sa-east-1",
    "us-east-1",
    "us-east-2",
    "us-west-1",
    "us-west-2",
    "ca-central-1",
];

pub(super) struct Ec2 {
    connector: HttpsConnector<HttpConnector>,
    openings: BTreeMap<&'static str, Opening>,
    credentials: Credentials,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Export {
    access_key_id: String,
    secret_access_key: String,
    session_token: Option<String>,
}

#[derive(Deserialize)]
struct Regions {
    #[serde(rename = "regionInfo")]
    regions: Items<WireRegion>,
}

fn connect(mut connector: HttpsConnector<HttpConnector>, host: String) -> Opening {
    let task = tokio::spawn(async move {
        let uri = format!("https://{host}/").parse()?;
        let io = connector.call(uri).await.map_err(|e| eyre::eyre!("{e}"))?;
        let (sender, connection) = http1::handshake(io).await?;
        tokio::spawn(connection);
        Ok(sender)
    });
    async move { task.await? }.boxed()
}

impl Ec2 {
    pub(super) async fn new(cli: &AwsCli, hints: &[&'static str]) -> Result<Self> {
        let mut http = HttpConnector::new();
        http.enforce_http(false);
        // avoid waiting another round trip after the TLS handshake
        http.set_nodelay(true);
        let connector = HttpsConnectorBuilder::new()
            .with_provider_and_platform_verifier(aws_lc_rs::default_provider())?
            .https_only()
            .enable_http1()
            .wrap_connector(http);
        let openings = hints
            .iter()
            .copied()
            .map(|region| {
                (
                    region,
                    connect(connector.clone(), format!("ec2.{region}.amazonaws.com")),
                )
            })
            .collect();
        let export: Export = cli
            .json(&["configure", "export-credentials", "--format", "process"])
            .await?;
        Ok(Self {
            connector,
            openings,
            credentials: Credentials::new(
                export.access_key_id,
                export.secret_access_key,
                export.session_token,
                None,
                "aws-cli",
            ),
        })
    }

    pub(super) async fn regions(&mut self) -> Result<Vec<WireRegion>> {
        let mut client = self.client("us-east-1").await?;
        let response: Regions = client
            .query("Action=DescribeRegions&Version=2016-11-15".into())
            .await?;
        self.openings
            .insert("us-east-1", ready(Ok(client.sender)).boxed());
        Ok(response.regions.items)
    }

    fn client(&mut self, region: &str) -> BoxFuture<'static, Result<RegionalClient>> {
        let opening = self.openings.remove(region);
        let connector = self.connector.clone();
        let region = region.to_owned();
        let credentials = self.credentials.clone();
        async move {
            ensure!(
                !region.is_empty()
                    && region
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'),
                "invalid EC2 region"
            );
            let host = format!("ec2.{region}.amazonaws.com");
            let sender = opening
                .unwrap_or_else(|| connect(connector, host.clone()))
                .await?;
            Ok(RegionalClient {
                region,
                host,
                credentials,
                sender,
            })
        }
        .boxed()
    }

    pub(super) fn instances(
        &mut self,
        region: &str,
    ) -> BoxFuture<'static, Result<Vec<WireInstance>>> {
        let client = self.client(region);
        async move { client.await?.instances().await }.boxed()
    }
}

struct RegionalClient {
    region: String,
    host: String,
    credentials: Credentials,
    sender: Sender,
}

impl RegionalClient {
    async fn instances(mut self) -> Result<Vec<WireInstance>> {
        let mut instances = Vec::new();
        let mut seen = BTreeSet::new();
        let mut next = None;
        loop {
            let page: Page = self.query(request_body(next.as_deref())).await?;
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

    async fn query<T: DeserializeOwned>(&mut self, body: String) -> Result<T> {
        let url = format!("https://{}/", self.host);
        let identity = self.credentials.clone().into();
        let params = v4::SigningParams::builder()
            .identity(&identity)
            .region(&self.region)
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
        let mut request = Request::post("/").header("host", &self.host);
        for (key, value) in headers.into_iter().chain(instructions.headers()) {
            request = request.header(key, value);
        }
        self.sender.ready().await?;
        let response = self
            .sender
            .send_request(request.body(Full::new(Bytes::from(body)))?)
            .await?;
        ensure!(
            response.status().is_success(),
            "EC2 returned {}",
            response.status()
        );
        let response = response.into_body().collect().await?.to_bytes();
        quick_xml::de::from_reader(response.as_ref()).wrap_err("parse EC2 response")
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
    use super::{request_body, Page, Regions};
    use quick_xml::de::from_str;

    #[test]
    fn discovers_opt_in_regions_outside_the_connection_hints() {
        let response: Regions = from_str(
            "<DescribeRegionsResponse><regionInfo><item><regionName>af-south-1</regionName></item></regionInfo></DescribeRegionsResponse>",
        ).unwrap();
        assert_eq!(response.regions.items.len(), 1);
        assert_eq!(response.regions.items[0].region_name, "af-south-1");
    }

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
