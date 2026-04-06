# IBC Bridge Monitor

A full-stack local IBC observability project with:

- **Two Cosmos chains** (`chain-a`, `chain-b`) running in Docker
- **Hermes relayer** for IBC packet relay
- **Rust + Axum backend** for packet indexing and API
- **React frontend** for packet visualization

This README gives a complete runbook: bootstrap, relay setup, transaction execution, and verification.

---

## Architecture

- `docker-compose.yml` starts `chain-a`, `chain-b`, and `relayer`
- `backend` listens to Tendermint WebSocket tx events and stores packet data
- `frontend` polls backend API and displays packet rows

---

## Prerequisites

- Docker + Docker Compose
- Rust toolchain (stable)
- Node.js + npm
- `python3` (used in one helper command)

---

## 1) Start the chains and relayer container

From project root:

```bash
docker compose down -v
docker compose up -d
```

Check containers:

```bash
docker compose ps
```

---

## 2) Start backend and frontend

### Backend

```bash
cd backend
cargo run
```

Expected logs include:
- WebSocket connected to `ws://localhost:26657/websocket`
- WebSocket connected to `ws://localhost:26659/websocket`
- API listening on `0.0.0.0:3001`

### Frontend

```bash
cd frontend
npm install
npm run dev
```

Open:
- Frontend: `http://localhost:5173`
- Backend API: `http://localhost:3001/api/packets`

---

## 3) Configure Hermes relayer (one-time after clean reset)

Create relayer config folder:

```bash
mkdir -p networks/relayer
```

Create `networks/relayer/config.toml`:

```toml
[global]
log_level = 'info'

[mode.clients]
enabled = true
refresh = true
misbehaviour = true

[mode.connections]
enabled = true

[mode.channels]
enabled = true

[mode.packets]
enabled = true
clear_interval = 100
clear_on_start = true
tx_confirmation = true

[[chains]]
id = 'chain-a'
type = 'CosmosSdk'
rpc_addr = 'http://chain-a:26657'
grpc_addr = 'http://chain-a:9090'
event_source = { mode = 'push', url = 'ws://chain-a:26657/websocket', batch_delay = '500ms' }
rpc_timeout = '10s'
account_prefix = 'wasm'
key_name = 'relayer'
store_prefix = 'ibc'
default_gas = 200000
max_gas = 2000000
gas_price = { price = 0.025, denom = 'ucosm' }
gas_multiplier = 1.2
max_msg_num = 30
max_tx_size = 180000
clock_drift = '5s'
max_block_time = '30s'
trusting_period = '14days'
trust_threshold = { numerator = '1', denominator = '3' }
address_type = { derivation = 'cosmos' }

[[chains]]
id = 'chain-b'
type = 'CosmosSdk'
rpc_addr = 'http://chain-b:26657'
grpc_addr = 'http://chain-b:9090'
event_source = { mode = 'push', url = 'ws://chain-b:26657/websocket', batch_delay = '500ms' }
rpc_timeout = '10s'
account_prefix = 'wasm'
key_name = 'relayer'
store_prefix = 'ibc'
default_gas = 200000
max_gas = 2000000
gas_price = { price = 0.025, denom = 'ucosm' }
gas_multiplier = 1.2
max_msg_num = 30
max_tx_size = 180000
clock_drift = '5s'
max_block_time = '30s'
trusting_period = '14days'
trust_threshold = { numerator = '1', denominator = '3' }
address_type = { derivation = 'cosmos' }
```

Generate relayer mnemonic and persist it:

```bash
MNEMONIC="$(docker exec chain-a sh -lc 'wasmd keys add relayer --keyring-backend test --output json' | python3 -c 'import sys, json; print(json.load(sys.stdin)["mnemonic"])')"
echo "$MNEMONIC" > networks/relayer/relayer-mnemonic.txt
chmod 600 networks/relayer/relayer-mnemonic.txt
```

Recover same key in `chain-b` keyring:

```bash
cat networks/relayer/relayer-mnemonic.txt | docker exec -i chain-b sh -lc 'wasmd keys add relayer --recover --keyring-backend test'
```

Add key to Hermes keyring:

```bash
docker exec relayer hermes keys add --chain chain-a --mnemonic-file /home/hermes/.hermes/relayer-mnemonic.txt --key-name relayer
docker exec relayer hermes keys add --chain chain-b --mnemonic-file /home/hermes/.hermes/relayer-mnemonic.txt --key-name relayer
```

Fund relayer account on both chains:

```bash
RELAYER_A_ADDR=$(docker exec chain-a sh -lc 'wasmd keys show relayer -a --keyring-backend test')
RELAYER_B_ADDR=$(docker exec chain-b sh -lc 'wasmd keys show relayer -a --keyring-backend test')

docker exec chain-a sh -lc "wasmd tx bank send validator $RELAYER_A_ADDR 20000000ucosm --chain-id chain-a --keyring-backend test -y --fees 5000ucosm"
docker exec chain-b sh -lc "wasmd tx bank send validator $RELAYER_B_ADDR 20000000ucosm --chain-id chain-b --keyring-backend test -y --fees 5000ucosm"
```

Create channel:

```bash
docker exec relayer hermes create channel \
  --a-chain chain-a --b-chain chain-b \
  --a-port transfer --b-port transfer \
  --new-client-connection --yes
```

Verify channel:

```bash
docker exec relayer hermes query channels --chain chain-a --show-counterparty
```

Start relayer in foreground (keep running):

```bash
docker exec -it relayer hermes start
```

---

## 4) Execute IBC transactions

### A -> B transfer

```bash
DST_ADDR=$(docker exec chain-b sh -lc 'wasmd keys show user-b -a --keyring-backend test')
docker exec chain-a sh -lc "wasmd tx ibc-transfer transfer transfer channel-0 $DST_ADDR 2500000ucosm --from validator --chain-id chain-a --keyring-backend test --fees 5000ucosm --broadcast-mode sync -y"
```

### B -> A transfer

```bash
DST_ADDR=$(docker exec chain-a sh -lc 'wasmd keys show validator -a --keyring-backend test')
docker exec chain-b sh -lc "wasmd tx ibc-transfer transfer transfer channel-0 $DST_ADDR 1750000ucosm --from user-b --chain-id chain-b --keyring-backend test --fees 5000ucosm --broadcast-mode sync -y"
```

Notes:
- `height: "0"` in `--broadcast-mode sync` is expected for this `wasmd` behavior.
- Reason: `sync` mode returns once the transaction is accepted by CheckTx/mempool, before final DeliverTx commit details are returned by the node.
- As a result, immediate CLI output may show empty `logs/events` even though the txhash is valid.
- For end-to-end confirmation, use backend API (`/api/packets`) and Hermes relay logs.

---

## 5) Verify indexed packets

```bash
curl "http://localhost:3001/api/packets"
```

Frontend should update and display rows in the packet table.

---

## Troubleshooting

### Hermes says config not found
- Ensure relayer volume maps to `/home/hermes/.hermes` in `docker-compose.yml`.

### Hermes says account not found
- Relayer key exists but is not funded on-chain.
- Re-run relayer funding commands.

### Backend stops ingesting
- If WebSocket listeners exit, restart backend with `cargo run`.

### Empty frontend table
- Verify:
  - backend running on `:3001`
  - relayer running
  - channel exists
  - `/api/packets` returns rows

---

## Docs

- `docs/part-1-ibc-docker.md`
- `docs/part-2-rust-backend.md`
- `docs/part-3-react-frontend.md`
- `docs/part-4-production-best-practices.md`
- `docs/production-best-practices-reference.md`

