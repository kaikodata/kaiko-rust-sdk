//! Rust client for the Kaiko gRPC market data API: the generated
//! [tonic](https://docs.rs/tonic) clients and [prost](https://docs.rs/prost)
//! messages for every Kaiko stream.
//!
//! Each service has a `*_client` module holding its client, for example
//! [`stream_trades_service_v1_client::StreamTradesServiceV1Client`]. Examples live in
//! <https://github.com/kaikodata/kaiko-sdk-examples>.

include!("gen/kaikosdk/kaikosdk.rs");
