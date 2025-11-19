# Status Message

## Project Description
The Status Message contract enables users to set and retrieve status messages on the Stellar blockchain. It allows addresses to post status updates that are permanently recorded and can be viewed by anyone. This provides a decentralized way to share status information that cannot be altered once posted. The contract uses minimal storage to keep costs affordable.

This contract is perfect for individuals, organizations, or platforms that want to share status updates in a permanent and verifiable way. By storing status messages on the blockchain, you create a permanent record that cannot be deleted or altered. The contract is ideal for personal status updates, organizational announcements, public declarations, or any scenario where you want to share information that will be preserved permanently.

**Key Benefits:**
- **Permanent Records**: Status messages are stored permanently on the blockchain
- **No Deletion**: Messages cannot be deleted or removed once posted
- **Transparency**: All status messages are publicly verifiable
- **Decentralized**: No central authority can control or censor messages
- **Cost-Effective**: Low storage costs for maintaining status messages
- **Global Access**: Status messages can be viewed from anywhere

![Contract Explorer](img/contract-explorer.png)

**Contract Address:** `CDTXMIZIHYNXEU3CUR42ZV3PR2G243UB7EYEQFEBQLAM2YPWULI4FKQZ`

**View on Stellar Expert:** [https://stellar.expert/explorer/testnet/contract/CDTXMIZIHYNXEU3CUR42ZV3PR2G243UB7EYEQFEBQLAM2YPWULI4FKQZ](https://stellar.expert/explorer/testnet/contract/CDTXMIZIHYNXEU3CUR42ZV3PR2G243UB7EYEQFEBQLAM2YPWULI4FKQZ)

## Features
- Simple getter function to retrieve status messages
- Simple setter function to set status messages
- Basic storage model using address-to-message mapping
- Minimal, gas-efficient logic

## Building the Contract

To build use:
```bash
stellar contract build
```

## Deploy to Testnet
Run:

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/project-34.wasm \
  --source-account alice \
  --network testnet \
  --alias project-34
```


