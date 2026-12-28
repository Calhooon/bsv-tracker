# The rows of the pace

`reoffer_pace_vectors.json` is a copy, byte for byte, of the shared rows of the pace that
bsv-stack-lean holds at commit `66c54151a80203f901633b30b0589bdc25e9254c`.
`tests/pace_rows.rs` pins its sha256 and replays every row through `pace::next_act`. A new copy
moves the commit here and the pin there.
