use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize)]
pub struct PairConfig {
    pub id: &'static str,
    pub ticker_a: &'static str,
    pub name_a: &'static str,
    pub ticker_b: &'static str,
    pub name_b: &'static str,
}

pub fn get_universe(code: &str) -> Vec<PairConfig> {
    if code.eq_ignore_ascii_case("india") {
        vec![
            PairConfig {
                id: "HDFCBANK-ICICIBANK",
                ticker_a: "HDFCBANK.NS",
                name_a: "HDFC Bank",
                ticker_b: "ICICIBANK.NS",
                name_b: "ICICI Bank",
            },
            PairConfig {
                id: "TCS-INFY",
                ticker_a: "TCS.NS",
                name_a: "TCS",
                ticker_b: "INFY.NS",
                name_b: "Infosys",
            },
            PairConfig {
                id: "SUNPHARMA-DRREDDY",
                ticker_a: "SUNPHARMA.NS",
                name_a: "Sun Pharma",
                ticker_b: "DRREDDY.NS",
                name_b: "Dr Reddy's Laboratories",
            },
        ]
    } else {
        vec![
            PairConfig {
                id: "PEP-KO",
                ticker_a: "PEP",
                name_a: "PepsiCo",
                ticker_b: "KO",
                name_b: "Coca-Cola",
            },
            PairConfig {
                id: "MSFT-GOOGL",
                ticker_a: "MSFT",
                name_a: "Microsoft",
                ticker_b: "GOOGL",
                name_b: "Alphabet",
            },
            PairConfig {
                id: "NVDA-AMD",
                ticker_a: "NVDA",
                name_a: "NVIDIA",
                ticker_b: "AMD",
                name_b: "AMD",
            },
        ]
    }
}
