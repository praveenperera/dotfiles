# `cmd` secrets setup on a new computer

The shell loads private values from `~/.secrets.zsh`. The dotfiles `zshrc` sources this file when a new Zsh shell starts. Do not use `~/.secrets.sh`, and do not commit the secrets file to this repository.

This is also the general shell secrets file. It currently contains API keys for CLIProxy, Cloudflare, DigitalOcean, Greptile, Groq, OpenAI, OpenAlex, and Semantic Scholar. Copy the complete file to preserve those services. If the file is not available, create replacement keys in each service dashboard.

`cmd` also uses login data from AWS, GitHub CLI, Codex, Google Cloud CLI, and 1Password CLI. These credentials are not all in `~/.secrets.zsh`.

## Preferred setup: copy from the current computer

Use an encrypted transfer method to copy these files from the old computer:

```text
~/.secrets.zsh
~/.aws/config
~/.local/bin/aws-secrets-credentials
```

Restore the file permissions:

```sh
chmod 600 ~/.secrets.zsh
chmod 600 ~/.aws/config
chmod 755 ~/.local/bin/aws-secrets-credentials
```

The current setup does not use `~/.aws/credentials`.

## Values in `~/.secrets.zsh` used by agent skills

`orchestrate` in [away mode](../agents/skills/orchestrate/references/away.md) sends ntfy notifications to the topic in `RUN_AUTO_NTFY_TOPIC`. Anyone who knows the topic can read and post to it, so keep it out of Git:

```sh
export RUN_AUTO_NTFY_TOPIC="..."
```

Subscribe to the same topic in the ntfy app on the phone. Agents on `code` and `ai5090` need the value too. Run `just sync-agent-secrets` from the homelab repository to copy it there.

## Values in `~/.secrets.zsh` used by `cmd`

Keep these entries as Zsh exports:

```sh
export CLOUDFLARE_ACCOUNT_ID="..."
export CMD_CLOUDFLARE_BILLING_API_TOKEN="..."
export CMD_CLOUDFLARE_REDIRECT_API_TOKEN="..."
export AWS_LOCAL_AUTOMATION_ACCESS_KEY_ID="..."
export AWS_LOCAL_AUTOMATION_SECRET_ACCESS_KEY="..."
export CMD_CLOUDLEASE_OPERATOR_TOKEN="..."
export CMD_GCP_BILLING_ACCOUNT_EMAIL="ppraveen25@gmail.com"
export CMD_GCP_PROJECT="gen-lang-client-0828469940"
export CMD_GCP_BILLING_BQ_TABLE="gen-lang-client-0828469940.billing.gcp_billing_export_v1_01F7A9_33C44E_F1CDD1"
```

The GCP table example assumes a dataset named `billing`. See [Personal GCP billing](#personal-gcp-billing) before setting it.

`cmd billing` uses the Cloudflare billing token and AWS credentials. It also reads `CMD_CLOUDLEASE_OPERATOR_TOKEN`, the read-only operator token of the cloudlease machines Worker. It uses this token to show each provider's cloudlease spend for the current UTC month, including machines that already shut down, beside the billed cost. That figure is not added to the grand total. Without the token, the overview shows an error line in its Cloudlease section and the rest of the report still works. `CMD_CLOUDLEASE_URL` overrides the Worker URL, which defaults to `https://cloudlease-machines.avencera.workers.dev`. `cmd cloudflare redirect` uses `CMD_CLOUDFLARE_REDIRECT_API_TOKEN`.

Cost Explorer lags actual AWS usage by hours, so `cmd billing` also scans every enabled region for running EC2 instances and prices each one from the current Spot price or the on-demand list price. That scan needs `ec2:DescribeRegions`, `ec2:DescribeInstances`, `ec2:DescribeSpotPriceHistory` and `pricing:GetProducts` on top of `ce:GetCostAndUsage`. Its costs leave out instances it cannot price, such as Windows, and say so. `cmd billing aws --no-live` skips the scan.

DigitalOcean billing has no entry in this file. It runs `doctl auth token`, which reads the OAuth login that `doctl auth login` saves and renews on its own. On a machine without a browser, run `doctl auth login --no-browser --callback-port 53682`, approve the printed link on another device, then open the `http://127.0.0.1:53682/callback?...` address it redirects to on this machine with `curl`. Setting `DIGITALOCEAN_BILLING_TOKEN` or `DIGITALOCEAN_TOKEN` overrides the doctl login. If DigitalOcean rejects that token, `cmd billing` prints a warning and uses the doctl login instead, so remove an expired token to silence the warning.

Modal billing has no entry in this file. It runs the `modal` CLI, which reads its own credentials from `~/.modal.toml`. Set that file up with `modal token new`. `MODAL_PROFILE` selects the workspace when the file holds more than one.

The AWS `default` and `local-automation` profiles use the two `AWS_LOCAL_AUTOMATION_*` values through `~/.local/bin/aws-secrets-credentials`. The `infraops-admin` profile uses an AWS CLI login session.

`GITHUB_TOKEN` and `GH_TOKEN` are optional. Most GitHub operations use `gh auth token` when these variables are not set. `cmd install` only reads `GITHUB_TOKEN`, but public GitHub releases do not normally need it.

Do not put tokens on the command line because shell history can retain them. Do not print the file when checking the setup.

## If the old computer is not available

- **Cloudflare:** In the Cloudflare dashboard, copy the account ID and create a new API token with **Account Billing Read** permission. Save them as `CLOUDFLARE_ACCOUNT_ID` and `CMD_CLOUDFLARE_BILLING_API_TOKEN`.
- **DigitalOcean:** Run `doctl auth login`. A personal access token with the `billing:read` scope saved as `DIGITALOCEAN_BILLING_TOKEN` still works, but it takes precedence over the doctl login. Once it expires, each run warns and falls back to the doctl login until you replace or remove it.
- **AWS local automation:** Create or recover the access key for the same IAM identity. Save the key ID and secret access key in the two `AWS_LOCAL_AUTOMATION_*` variables. Restore the helper and `~/.aws/config` from a trusted backup.
- **AWS `infraops-admin`:** Recreate the AWS CLI login session in `~/.aws/config`, then run `aws login --profile infraops-admin`. This profile does not use `~/.aws/credentials` in the current setup.
- **Cloudflare redirects:** Create a token with the access that the redirect commands need. Save it as `CMD_CLOUDFLARE_REDIRECT_API_TOKEN`.
- **cloudlease operator token:** Make a new token with `printf 'clo_%s' "$(openssl rand -hex 32)"`. Save it as `CMD_CLOUDLEASE_OPERATOR_TOKEN`. Then put its sha256 on the Worker from the Mac mini (`ssh main`), where the wrangler login is: `printf %s "$CMD_CLOUDLEASE_OPERATOR_TOKEN" | shasum -a 256 | cut -d' ' -f1 | tr -d '\n' | wrangler secret put OPERATOR_TOKEN_SHA256 --name cloudlease-machines`. The new hash replaces the old one, so the old token stops working.
- **Modal:** Install the Modal CLI, then run `modal token new` to write a new `~/.modal.toml`. Billing reports need a Team or Enterprise workspace plan.

Revoke old provider tokens if the old computer was lost or was not erased securely.

## GitHub CLI authentication

GitHub tokens are in the system keyring in the current setup. They are not in `~/.secrets.zsh` or `~/.config/gh/hosts.yml`.

On the new computer, run:

```sh
gh auth login
gh auth setup-git
gh auth status
```

This supplies credentials for `cmd pr-context`, `cmd better-context`, private Git repositories, and GitHub API metadata.

## Codex authentication

Codex access and refresh tokens are in these files:

```text
~/.codex/auth.json
~/.codex/profiles/*/auth.json
```

Do not commit these files. A new login is better than a manual copy. The current setup has the saved profile `a`:

```sh
cmd codex login a
cmd codex switch a
cmd codex list
```

Use `cmd codex login <name>` again for each extra profile that you want to restore.

## Google Cloud authentication

`cmd gcloud` reads project and cluster metadata from `cmd/secrets/ln.yaml` and `cmd/secrets/sq.yaml`. It uses the active Google Cloud CLI credentials in `~/.config/gcloud/` for access.

On the new computer, authenticate again instead of copying the credential database:

```sh
gcloud auth login
gcloud auth list
```

Then restore the ignored metadata files with the 1Password steps below.

### Personal GCP billing

`cmd billing gcp` and `cmd b` do **not** use the active `gcloud` account or project. On `main` these can belong to Sequence/InfraOps. Set both `CMD_GCP_BILLING_ACCOUNT_EMAIL` and `CMD_GCP_PROJECT` exactly as above. Add the personal login without changing the active account:

```sh
gcloud auth login ppraveen25@gmail.com --no-activate
```

`cmd` requests a token with the pinned account and project, then checks the token's verified email with Google before it calls Compute Engine or BigQuery. It does not use Application Default Credentials or the work metadata files.

For month-to-date costs, set up the export once:

1. In the Google Cloud console, select billing account `01F7A9-33C44E-F1CDD1`. Open **Billing → Billing export → BigQuery export → Standard usage cost → Edit settings**.
2. Choose project `gen-lang-client-0828469940`, create or select a dataset (for example `billing` in the US multi-region), and save. Allow time for the first rows to arrive. The export can lag actual usage and may not cover earlier days.
3. Set `CMD_GCP_BILLING_BQ_TABLE` to the full table ID shown in BigQuery, with dots between project, dataset and table. The detailed `gcp_billing_export_resource_v1_01F7A9_33C44E_F1CDD1` table also works. Use only one export. The login needs BigQuery Job User on the project and BigQuery Data Viewer on the dataset, or equivalent permissions. Queries can incur BigQuery charges.

`cmd b gcp --output json` reports gross `total_cost`, signed `credits` and `net_cost` for this project's usage in the current UTC month. The overview sums only the net cost. Without the table, the report still shows running VMs and the overview still shows Cloudlease spend, but the grand total excludes GCP.

The live scan needs `compute.instances.list`. It shows running Cloudlease and standalone VMs across all zones. Hourly USD estimates use December 2026 regional Spot compute rates for `g4-standard-48` and conservative Cloudlease class ceilings for other known configurations. Unsupported configurations are marked unpriced. The month estimate counts only the current run since the later of the last start and UTC month start. It overlaps both the export and Cloudlease spend; neither live figure enters the grand total. `cmd b gcp --no-live` skips this scan.

## 1Password-backed `cmd` secrets

The following commands use the 1Password CLI and the `CLI` vault:

- `cmd secret get`, `save`, and `update`
- `cmd file encrypt`, `decrypt`, and `init`
- `cmd vault encrypt` and `decrypt`
- `cmd terraform init`, `encrypt`, `decrypt`, and `run`

Enable the 1Password desktop-app CLI integration or sign in with `op`. Check access without showing secrets:

```sh
op whoami
```

The `CLI` vault contains the `cmd_secrets` item. Its `ln.yaml` and `sq.yaml` fields restore the ignored local files:

```sh
mkdir -p cmd/secrets
cmd secret save
cmd release
```

`cmd` includes these YAML files at build time. Run `cmd release` after `cmd secret save` so the installed binary contains the restored metadata.

The same vault contains the age encryption keys that are named in the first line of each encrypted file. No local age identity file is used.

## Verify the setup

Start a new shell so `~/.secrets.zsh` is loaded:

```sh
exec zsh
```

Check that the required variable names are set without printing their values:

```sh
for name in \
  CLOUDFLARE_ACCOUNT_ID \
  CMD_CLOUDFLARE_BILLING_API_TOKEN \
  CMD_CLOUDFLARE_REDIRECT_API_TOKEN \
  CMD_GCP_BILLING_ACCOUNT_EMAIL \
  CMD_GCP_PROJECT \
  CMD_GCP_BILLING_BQ_TABLE \
  AWS_LOCAL_AUTOMATION_ACCESS_KEY_ID \
  AWS_LOCAL_AUTOMATION_SECRET_ACCESS_KEY
do
  if [[ -n ${(P)name} ]]; then
    print "$name: set"
  else
    print "$name: missing"
  fi
done
```

Then run:

```sh
cmd billing
cmd billing --output json
cmd b gcp
cmd b gcp --output json
gh auth status
cmd codex list
gcloud auth list
op whoami
```

If a provider fails, `cmd b` still totals the successful providers after credits. It marks the total as partial and names the excluded providers. JSON keeps `grand_total` and sets `complete` to `false`. The command still exits nonzero for provider failures. There is no numeric total if all providers fail, none report an amount, or their currencies differ.
