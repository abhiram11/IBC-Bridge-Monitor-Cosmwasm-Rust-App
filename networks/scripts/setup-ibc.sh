#!/bin/sh

echo "Waiting for Chain A and Chain B to start..."
sleep 15

# Use the same mnemonics as the validators so the relayer has funds
MNEMONIC="notice oak worry limit wrap speak morning plasma roof this useless hybrid"

# Save mnemonic to a file for hermes to read
echo "$MNEMONIC" > /tmp/mnemonic.txt

echo "Adding keys to hermes..."
hermes keys add --chain chain-a --mnemonic-file /tmp/mnemonic.txt
hermes keys add --chain chain-b --mnemonic-file /tmp/mnemonic.txt

echo "Creating IBC connection and channel..."
# Create a channel for token transfers (port 'transfer')
hermes create channel --a-chain chain-a --b-chain chain-b --a-port transfer --b-port transfer --new-client-connection --yes

echo "Starting Relayer..."
hermes start
