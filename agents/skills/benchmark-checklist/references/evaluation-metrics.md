# Evaluation metrics

For accuracy metrics such as DER, WER, or eval scores, also check comparability:

- Both sides use the same dataset, split, files, and reference labels. A number on a different dataset is a different claim.
- Scoring settings match, such as collar, overlap handling, and normalization.
- Nothing was tuned on the test split. Thresholds and hyperparameters chosen on test data make the result optimistic.
- The gap holds across files or trials, not only in the aggregate.
