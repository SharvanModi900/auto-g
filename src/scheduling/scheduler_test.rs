//! Test for the scheduler functionality

use autoPR::scheduling::scheduler::{get_next_run_time, run_task, schedule_task};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Testing scheduler functionality...");

    // Test scheduling a task with a simpler cron expression
    // Using a valid cron expression: "0 2 * * *" means daily at 2 AM
    match schedule_task("0 2 * * *") {
        Ok(_) => println!("✅ Task scheduled successfully (daily at 2 AM)"),
        Err(e) => println!("❌ Failed to schedule task: {}", e),
    }

    // Test with another valid expression: "*/5 * * * *" means every 5 minutes
    match schedule_task("*/5 * * * *") {
        Ok(_) => println!("✅ Task scheduled successfully (every 5 minutes)"),
        Err(e) => println!("❌ Failed to schedule task: {}", e),
    }

    // Test getting next run time
    match get_next_run_time("0 2 * * *") {
        Ok(Some(next_run)) => println!("✅ Next run time: {}", next_run),
        Ok(None) => println!("⚠️  No next run time found"),
        Err(e) => println!("❌ Failed to get next run time: {}", e),
    }

    // Test running a task immediately (this will run for a few seconds)
    println!("🏃 Running task immediately...");
    match run_task().await {
        Ok(_) => println!("✅ Task completed successfully"),
        Err(e) => println!("❌ Task failed: {}", e),
    }

    println!("Scheduler test completed!");
    Ok(())
}
