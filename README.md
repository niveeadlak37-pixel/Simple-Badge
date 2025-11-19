# Simple Badge

## Project Description
The Simple Badge contract enables issuing and managing badges on the Stellar blockchain. It allows addresses to be associated with badge information, creating a secure and verifiable record of achievements. This provides a transparent way to recognize accomplishments that cannot be forged. The contract uses minimal storage to keep costs low.

This contract is perfect for platforms, organizations, or communities that want to issue verifiable achievement badges. By storing badges on the blockchain, you create a tamper-proof system where achievements cannot be forged or duplicated. Users can verify their badge ownership, and issuers can demonstrate transparency in badge distribution. This makes it ideal for gaming platforms, educational institutions, professional certifications, or any scenario where verifiable achievements are important.

**Key Benefits:**
- **Tamper-Proof**: Badges cannot be forged or duplicated
- **Verifiable**: Users can verify badge ownership on the blockchain
- **Transparent**: All badge issuances are publicly verifiable
- **Secure**: Cryptographic security ensures badge authenticity
- **Cost-Effective**: Low transaction costs for badge management
- **Global Access**: Badges can be issued and verified from anywhere

![Contract Explorer](img/contract-explorer.png)

**Contract Address:** `CARESKPPOQZNKILNBYIJZ3JGKV6UUGP7PHFCI3SRMCZRT6W4XJEEW5EJ`

**View on Stellar Expert:** [https://stellar.expert/explorer/testnet/contract/CARESKPPOQZNKILNBYIJZ3JGKV6UUGP7PHFCI3SRMCZRT6W4XJEEW5EJ](https://stellar.expert/explorer/testnet/contract/CARESKPPOQZNKILNBYIJZ3JGKV6UUGP7PHFCI3SRMCZRT6W4XJEEW5EJ)

## Features
- Simple getter function to retrieve badges
- Simple setter function to issue badges
- Basic storage model using address-to-badge mapping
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
  --wasm target/wasm32v1-none/release/project-42.wasm \
  --source-account alice \
  --network testnet \
  --alias project-42
```


