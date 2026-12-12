//! Writes prices to an InfluxDB v2 compatible `/api/v2/write` endpoint
//! (InfluxDB itself, or a relay that accepts its line protocol).

use eyre::{Result, WrapErr};

use crate::api::SpotPrice;
use crate::config::InfluxDB2Config;

/// One line-protocol point per price: `price,id=price price=<value> <unix ms>`.
fn line_protocol(prices: &[SpotPrice]) -> String {
    prices
        .iter()
        .map(|p| {
            format!(
                "price,id=price price={:?} {}",
                p.price,
                p.start_date.timestamp_millis()
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub async fn publish_to_influxdb2(prices: &[SpotPrice], config: &InfluxDB2Config) -> Result<()> {
    let url = format!("{}/api/v2/write", config.host.trim_end_matches('/'));

    reqwest::Client::new()
        .post(&url)
        .query(&[
            ("org", config.org.as_str()),
            ("bucket", config.bucket.as_str()),
            ("precision", "ms"),
        ])
        .header("Authorization", format!("Token {}", config.token))
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(line_protocol(prices))
        .send()
        .await
        .wrap_err("InfluxDB write request failed")?
        .error_for_status()
        .wrap_err("InfluxDB rejected the write")?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};

    use super::*;

    #[test]
    fn formats_prices_as_line_protocol() {
        let start = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
        let prices = [
            SpotPrice {
                start_date: start,
                end_date: start + chrono::Duration::minutes(15),
                price: 12.0,
            },
            SpotPrice {
                start_date: start + chrono::Duration::minutes(15),
                end_date: start + chrono::Duration::minutes(30),
                price: -0.25,
            },
        ];
        assert_eq!(
            line_protocol(&prices),
            "price,id=price price=12.0 1767225600000\n\
             price,id=price price=-0.25 1767226500000"
        );
    }
}
