# The rows of the pace

`reoffer_pace_vectors.json` is a copy, byte for byte, of the wallet library's public file
`tests/vectors/reoffer_pace_vectors.json`, Calhooon/bsv-wallet-toolbox-rs at commit
`1b46fc5def3d1b2d377e0a376ccd51956cbf6b61`. `tests/pace_rows.rs` pins its sha256 and replays
every row through `pace::next_act`. A new copy moves the commit here and the pin there.
