# Mockmee SDK

Rust SDK and `mockmee` CLI for verifying receipts produced by the [Mockmee Go backend](https://github.com/Al-User12/mockmee-backend). The SDK can validate a downloaded JSON file offline, retrieve and verify a private receipt, and check a ZIP-321 testnet invoice. It depends on [Mockmee Packages](https://github.com/Al-User12/mockmee-packages) at the Git revision pinned in `Cargo.toml`.

## Build and install

Use a current stable Rust toolchain. You need GitHub read access to the packages repository. If your GitHub credential helper is managed by `gh`, configure it with `gh auth setup-git`, then let Cargo use the Git CLI.

```sh
export CARGO_NET_GIT_FETCH_WITH_CLI=true
cargo build --locked
cargo test --locked
cargo install --path . --locked
```

## Verify a receipt

Obtain the issuer's Ed25519 public key from a trusted source. A Mockmee backend exposes its configured key at `GET /v1/signing-key`; obtain that value directly from a backend you trust.

```sh
mockmee verify receipt.json --public-key "$MOCKMEE_ISSUER_PUBLIC_KEY"
```

For online retrieval, put the private order token in the `MOCKMEE_ORDER_TOKEN` environment variable and run the following. The downloaded JSON is written only after its issuer signature verifies.

```sh
mockmee fetch http://127.0.0.1:8080 "$MOCKMEE_ORDER_ID" --public-key "$MOCKMEE_ISSUER_PUBLIC_KEY" > receipt.json
mockmee check-payment-uri 'zcash:utest1…?amount=0.02000000'
```

The SDK's verification result attests to receipt integrity and issuer signature. Testnet payment confirmations are handled by the backend; on-chain receipt anchoring is a later milestone.
