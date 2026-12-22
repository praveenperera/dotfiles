# Setup

## Start here

Install and authenticate the HeyGen CLI to unlock the OAuth free-usage path for catalog search, TTS, and avatar video, then verify the machine:

```bash
curl -fsSL https://static.heygen.ai/cli/install.sh | bash
heygen update
heygen auth login --oauth
node <SKILL_DIR>/scripts/resolve.mjs --doctor
```

Use OAuth for web-plan/free allowances where eligible; API-key authentication follows API billing. The documented default path requires authenticated HeyGen CLI 0.3.0 or newer, Node 18 or newer, `ffmpeg`, and `ffprobe`; `--doctor` fails when any is unhealthy. Individual local-only operations may need only their selected local provider.
