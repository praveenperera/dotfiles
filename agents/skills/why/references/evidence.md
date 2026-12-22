# Weigh and return the answer

## Weigh the result

Classify every claim:

- **Direct:** a source states the reason; cite it next to the claim
- **Supported:** several facts point to a reason that no source states; list them
- **Inferred:** a reasonable reading with nothing explicit behind it; show the chain of reasoning and hedge the wording
- **Unknown:** the record does not support an answer; say what you searched and with which terms

Use words like "because" and "was designed to" only for direct or supported claims. Give stable citations such as commit hashes, pull request numbers, ticket IDs, session timestamps, document paths, and file symbols. Do not cite code behavior as proof of its own motivation. Do not assume the most recent commit explains the current shape; trace back to the change that introduced it.

## Return

State the answer first. Then give the direct evidence, supported inferences, competing explanations when they matter, the sources consulted with one line each (including empty and skipped ones), and material gaps.

If the user plans to change the code, finish with what the evidence says to preserve, what is safe to change, what to avoid, and the main risk.

This is a read-only skill. Do not change external records or code unless the user separately asks for that action. Keep private conversation details out of public artifacts.
