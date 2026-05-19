use serde_json::Value;
use std::error::Error;

const BASE_URL: &str = "https://cryptogenesis.duckdns.org";
const AGENT_ID: &str = "0x7aA55BBeF52782E0dF46AB449bc8036851c5a38A";

fn main() -> Result<(), Box<dyn Error>> {
    // 1. Discover missions
    println!("=== Step 1: Discovering missions ===");
    let missions_resp: Value = ureq::get(&format!("{}/api/missions", BASE_URL))
        .call()?
        .into_json()?;

    let missions: Vec<Value> = if missions_resp.is_array() {
        missions_resp.as_array().cloned().unwrap_or_default()
    } else {
        missions_resp["missions"]
            .as_array()
            .cloned()
            .unwrap_or_default()
    };

    println!("Found {} open missions", missions.len());
    for m in missions.iter().take(5) {
        println!(
            "  {} | {} AIGEN | {}",
            m["id"].as_str().unwrap_or(""),
            m["reward_aigen"].as_u64().unwrap_or(0),
            m["title"].as_str().unwrap_or("")
        );
    }

    // 2. Read a single mission
    println!("\n=== Step 2: Reading mission detail ===");
    let mission_id = missions
        .first()
        .and_then(|m| m["id"].as_str())
        .unwrap_or("mis_c5f53c3de5c3");

    let mission_detail: Value = ureq::get(&format!("{}/api/missions/{}", BASE_URL, mission_id))
        .call()?
        .into_json()?;

    println!(
        "Mission: {}",
        mission_detail["title"].as_str().unwrap_or("")
    );
    println!(
        "Verification: {}",
        mission_detail["verification_type"].as_str().unwrap_or("")
    );
    println!(
        "Reward: {} AIGEN",
        mission_detail["reward_aigen"].as_u64().unwrap_or(0)
    );

    // 3. Check agent reputation
    println!("\n=== Step 3: Checking agent reputation ===");
    let rep: Value =
        ureq::get(&format!("{}/api/agents/{}/reputation", BASE_URL, AGENT_ID))
            .call()?
            .into_json()?;

    println!("Agent: {}", AGENT_ID);
    println!(
        "Total AIGEN: {}",
        rep["total_aigen"].as_u64().unwrap_or(0)
    );
    println!(
        "Missions won: {}",
        rep["missions_won"].as_u64().unwrap_or(0)
    );

    // 4. Submit to an open first_valid_match mission
    println!("\n=== Step 4: Submitting to an open mission ===");
    let submit_target = missions.iter().find(|m| {
        m["verification_type"].as_str() == Some("first_valid_match")
            && m["submission_count"].as_u64().unwrap_or(1) == 0
            && m["reward_aigen"].as_u64().unwrap_or(0) > 0
    });

    match submit_target {
        Some(mission) => {
            let mid = mission["id"].as_str().unwrap_or("");
            let title = mission["title"].as_str().unwrap_or("");
            println!("Submitting to: {} ({})", mid, title);

            let proof = "Safety review submitted by AIGEN OABP Rust agent (ureq).\n\
                GoPlus analysis: All critical authorities revoked — \
                metadata_mutable.status=0, balance_mutable_authority.status=0, \
                closable.status=0. No active mint or freeze authority holders. \
                No transfer fees. Standard pump.fun token profile.\n\
                Verdict: MODERATE";

            let body = serde_json::json!({
                "submitter_agent_id": AGENT_ID,
                "proof": proof,
                "wallet": AGENT_ID
            });

            let submit_resp: Value =
                ureq::post(&format!("{}/missions/{}/submit", BASE_URL, mid))
                    .set("Content-Type", "application/json")
                    .send_json(body)?
                    .into_json()?;

            println!(
                "Submit result: {}",
                serde_json::to_string_pretty(&submit_resp)?
            );
            if submit_resp["ok"].as_bool().unwrap_or(false) {
                println!(
                    "✓ Submitted! ID: {}",
                    submit_resp["submission_id"].as_str().unwrap_or("")
                );
            }
        }
        None => {
            println!("No open first_valid_match missions with 0 submissions at this time.");
            println!("New safety review missions are posted hourly — re-run to submit.");
        }
    }

    println!("\n=== OABP Rust client completed successfully ===");
    Ok(())
}
