#!/bin/sh
set -e

GENESIS="/root/.wasmd/config/genesis.json"

# Healthy existing chain: skip re-init
if [ -f "$GENESIS" ] && grep -q '"validators":[[:space:]]*\[[[:space:]]*{' "$GENESIS"; then
  echo "Chain already initialized with validator."
  exit 0
fi

# Stale/broken partial state: clean and rebuild
if [ -d "/root/.wasmd/config" ] || [ -d "/root/.wasmd/data" ]; then
  echo "Invalid/incomplete genesis, reinitializing..."
  # Also wipe keyring-test so re-init does not fail on duplicate key names.
  rm -rf /root/.wasmd/config /root/.wasmd/data /root/.wasmd/keyring-test
fi

echo "Initializing Chain B..."

# 2. Initialize
wasmd init chain-b-node --chain-id chain-b

# 3. Add keys if missing (idempotent across restarts)
if ! wasmd keys show validator -a --keyring-backend test >/dev/null 2>&1; then
  wasmd keys add validator --keyring-backend test >/dev/null
fi
if ! wasmd keys show user-b -a --keyring-backend test >/dev/null 2>&1; then
  wasmd keys add user-b --keyring-backend test >/dev/null
fi

# 5. Add Genesis Accounts
VAL_ADDR=$(wasmd keys show validator -a --keyring-backend test)
USER_ADDR=$(wasmd keys show user-b -a --keyring-backend test)

wasmd genesis add-genesis-account $VAL_ADDR 100000000000ucosm,100000000000stake
wasmd genesis add-genesis-account $USER_ADDR 100000000000ucosm,100000000000stake

# 6. Generate Gentx
wasmd genesis gentx validator 100000000ucosm --chain-id chain-b --keyring-backend test

# 7. Collect Gentxs (Crucial to avoid "empty validator set" error, (moves the gentx into genesis.json))
wasmd genesis collect-gentxs

# 8. Fix Bond Denom (Ensures ucosm is recognized as the main token)
sed -i 's/"bond_denom": "stake"/"bond_denom": "ucosm"/g' /root/.wasmd/config/genesis.json

# 9. Optimization & API Enablers
sed -i 's/timeout_commit = "5s"/timeout_commit = "1s"/g' /root/.wasmd/config/config.toml
sed -i 's/timeout_propose = "3s"/timeout_propose = "1s"/g' /root/.wasmd/config/config.toml
sed -i 's/enable = false/enable = true/g' /root/.wasmd/config/app.toml
sed -i 's/prometheus = false/prometheus = true/g' /root/.wasmd/config/config.toml

echo "Chain B initialization complete!"



# old

# #!/bin/sh

# # If the config already exists, we skip initialization
# if [ -d "/root/.wasmd/config" ]; then
#   echo "Chain B is already initialized."
#   exit 0
# fi

# echo "Initializing Chain B..."

# wasmd init chain-b-node --chain-id chain-b

# # Predictable mnemonics for local dev
# VALIDATOR_MNEMONIC="notice oak worry limit wrap speak morning plasma roof this useless hybrid"
# USER_MNEMONIC="trip abstract draw advice uncover prefer order scheme detail also review describe"

# # Add a validator account and a test user account
# echo $VALIDATOR_MNEMONIC | wasmd keys add validator --recover --keyring-backend test
# echo $USER_MNEMONIC | wasmd keys add user-b --recover --keyring-backend test

# wasmd add-genesis-account $(wasmd keys show validator -a --keyring-backend test) 100000000000ucosm,100000000000stake
# wasmd add-genesis-account $(wasmd keys show user-b -a --keyring-backend test) 100000000000ucosm,100000000000stake

# wasmd gentx validator 100000000stake --chain-id chain-b --keyring-backend test

# wasmd collect-gentxs

# sed -i 's/timeout_commit = "5s"/timeout_commit = "1s"/g' /root/.wasmd/config/config.toml
# sed -i 's/timeout_propose = "3s"/timeout_propose = "1s"/g' /root/.wasmd/config/config.toml

# sed -i 's/enable = false/enable = true/g' /root/.wasmd/config/app.toml
# sed -i 's/prometheus = false/prometheus = true/g' /root/.wasmd/config/config.toml

# echo "Chain B initialization complete!"
