pub struct PaymentResult {
    pub tx_hash: Option<String>,
    pub simulated: bool,
    pub success: bool,
    pub error: Option<String>,
}

pub fn execute_payment(_to: &str, _amount: f64, _network: &str) -> PaymentResult {
    // Check for STELLAR_SECRET_KEY env var — if missing, run in explicit stub mode
    let secret_present = std::env::var("STELLAR_SECRET_KEY").is_ok();

    if !secret_present {
        return PaymentResult {
            tx_hash: None,
            simulated: true,
            success: true,
            error: Some("STELLAR_SECRET_KEY not set; running in stub mode (simulated)".to_string()),
        };
    }

    // Real execution path would call the `stellar` CLI or RPC here.
    // For MVP we do not fake a tx_hash unless we actually connected to Testnet.
    PaymentResult {
        tx_hash: None,
        simulated: false,
        success: false,
        error: Some("Real Testnet execution not yet implemented in MVP".to_string()),
    }
}
