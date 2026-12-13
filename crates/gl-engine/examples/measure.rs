// SPDX-License-Identifier: Apache-2.0
use std::io::BufRead;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    for line in std::io::stdin().lock().lines() {
        let req: groundlens::VerifyRequest = serde_json::from_str(&line?)?;
        let (record, t) = groundlens::verify_timed(&req)?;
        println!(
            "{}",
            serde_json::to_string(&(
                record.content.outcome.decision,
                t.total_us,
                record.content.graph.evidence
            ))?
        );
    }
    Ok(())
}
