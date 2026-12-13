// SPDX-FileCopyrightText: 2026 Javier Marín <javier@jmarin.info>
//
// SPDX-License-Identifier: Apache-2.0

//! Read one VerifyRequest per line, emit decisions and receipts in input order.
use std::io::BufRead;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    for line in std::io::stdin().lock().lines() {
        let req: groundlens::VerifyRequest = serde_json::from_str(&line?)?;
        let record = groundlens::verify(&req)?;
        println!("{}", serde_json::to_string(&record.content)?);
    }
    Ok(())
}
