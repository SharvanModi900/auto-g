use cron::Schedule;
use std::str::FromStr;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing cron expressions...");

    // Test different cron formats
    let test_expressions = vec![
        "0 2 * * *",   // Daily at 2 AM
        "*/5 * * * *", // Every 5 minutes
        "0 0 * * 0",   // Weekly on Sunday at midnight
        "* * * * *",   // Every minute
    ];

    for expr in test_expressions {
        match Schedule::from_str(expr) {
            Ok(schedule) => {
                println!("✅ '{}' is valid", expr);
                if let Some(next) = schedule.upcoming(chrono::Local).next() {
                    println!("   Next run: {}", next);
                }
            }
            Err(e) => {
                println!("❌ '{}' is invalid: {}", expr, e);
            }
        }
    }

    Ok(())
}
