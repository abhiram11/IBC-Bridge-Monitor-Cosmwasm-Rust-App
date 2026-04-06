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

# 2. Initialize (Use the same chain-id as the gentx)
echo "Initializing Chain A..."
wasmd init chain-a-node --chain-id chain-a

# 3. Add key if missing (idempotent across restarts)
if ! wasmd keys show validator -a --keyring-backend test >/dev/null 2>&1; then
  wasmd keys add validator --keyring-backend test >/dev/null
fi

# 4. Add Genesis Account (Ensure enough 'ucosm' for the gentx)
VAL_ADDR=$(wasmd keys show validator -a --keyring-backend test)
wasmd genesis add-genesis-account $VAL_ADDR 100000000000ucosm,100000000000stake

# 5. Generate Gentx
# IMPORTANT: Must match staking.params.bond_denom (ucosm in this setup)
wasmd genesis gentx validator 100000000ucosm --chain-id chain-a --keyring-backend test

# 6. Collect Gentxs (This moves the gentx into genesis.json)
wasmd genesis collect-gentxs

# 7. Edit Genesis to match your ucosm gas prices (Optional but recommended)
# This replaces the default 'stake' with 'ucosm' as the bond denom if you prefer
sed -i 's/"bond_denom": "stake"/"bond_denom": "ucosm"/g' /root/.wasmd/config/genesis.json

# 8. Optimization & API Enablers
sed -i 's/timeout_commit = "5s"/timeout_commit = "1s"/g' /root/.wasmd/config/config.toml
# ... (your other sed commands)


# old

# #!/bin/sh

# # If the config already exists, we skip initialization
# if [ -d "/root/.wasmd/config" ]; then
#   echo "Chain A is already initialized."
#   exit 0
# fi

# echo "Initializing Chain A..."

# # Initialize the chain
# wasmd init chain-a-node --chain-id chain-a

# # Predictable mnemonics for local dev
# VALIDATOR_MNEMONIC="notice oak worry limit wrap speak morning plasma roof this useless hybrid"
# USER_MNEMONIC="trip abstract draw advice uncover prefer order scheme detail also review describe"

# # Add a validator account and a test user account
# echo $VALIDATOR_MNEMONIC | wasmd keys add validator --recover --keyring-backend test
# echo $USER_MNEMONIC | wasmd keys add user-a --recover --keyring-backend test

# # Give the accounts some tokens (ucosm is the staking/base variant)
# wasmd add-genesis-account $(wasmd keys show validator -a --keyring-backend test) 100000000000ucosm,100000000000stake
# wasmd add-genesis-account $(wasmd keys show user-a -a --keyring-backend test) 100000000000ucosm,100000000000stake

# # Create the validator transaction
# wasmd gentx validator 100000000stake --chain-id chain-a --keyring-backend test

# # Collect gentxs to finalize genesis
# wasmd collect-gentxs

# # Modify config to ensure fast block times for local testing
# sed -i 's/timeout_commit = "5s"/timeout_commit = "1s"/g' /root/.wasmd/config/config.toml
# sed -i 's/timeout_propose = "3s"/timeout_propose = "1s"/g' /root/.wasmd/config/config.toml

# # Enable REST API
# sed -i 's/enable = false/enable = true/g' /root/.wasmd/config/app.toml
# # Ensure prometheus is enabled if we want metrics later
# sed -i 's/prometheus = false/prometheus = true/g' /root/.wasmd/config/config.toml

# echo "Chain A initialization complete!"
