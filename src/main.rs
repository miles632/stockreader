use serde_json::{Value};
use serde::Deserialize;

use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, USER_AGENT};

#[derive(Deserialize, Debug)]
struct YahooResponse {
    chart: Chart,
}

#[derive(Deserialize, Debug)]
struct Chart {
    result: Vec<ChartResult>,
    error: Option<serde_json::Value>,
}

#[derive(Deserialize, Debug)]
struct ChartResult {
    timestamp: Vec<i64>,
    indicators: Indicators,
    meta: Meta,
}

#[derive(Deserialize, Debug)]
struct Indicators {
    quote: Vec<Quote>,
    adjclose: Vec<AdjClose>,
}

#[derive(Deserialize, Debug)]
struct Quote {
    open: Vec<f64>,
    high: Vec<f64>,
    low: Vec<f64>, 
    close: Vec<f64>, // bei einem Linechart wird nur close verwendet, 
                     // das andere ist für candlestick gedacht
    volume: Vec<u64>,
}

#[derive(Deserialize, Debug)]
struct AdjClose {
    adjclose: Vec<f64>,
}

#[derive(Deserialize, Debug)]
struct Meta {
    symbol: String,
    currency: String,
    dataGranularity: String,
    exchangeName: String,
    firstTradeDate: i64,
    range: String,
    #[serde(rename = "regularMarketPrice")]
    regular_market_price: f64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut headers = HeaderMap::new(); 
    headers.insert(USER_AGENT, "Mozilla/5.0".parse()?);

    let url = "https://query1.finance.yahoo.com/v8/finance/chart/%5EGSPC?interval=1d&range=1mo";

    let client = Client::new();
    let resp = client
        .get(url)
        .headers(headers)
        .send()?
        .text()?;

    let parsed: YahooResponse = serde_json::from_str(&resp)?;

    println!("{:#?}", parsed.chart.result[0].timestamp);

    Ok(())
}
