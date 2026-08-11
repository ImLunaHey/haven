# Haven Apple TV helper

Haven supervises this small local helper because modern Apple TV control combines
Apple's Companion, AirPlay and RAOP protocols. It uses the same `pyatv` controller
library as Home Assistant while the Rust service remains responsible for Haven's
device model, event pipeline, persistence, automation, history, realtime API and UI.

Install its pinned dependency into a private virtual environment:

```sh
python3.12 -m venv backend/.venv-apple-tv
backend/.venv-apple-tv/bin/pip install -r backend/helpers/apple_tv/requirements.txt
```

The helper communicates only over line-delimited JSON on its standard streams.
Pairing credentials are written to the private storage path configured in
`haven.toml`; they are never returned by the REST API.
