use watch::runner::WatchRunner;
use watch::types::Config;

#[tokio::main]
async fn main() {
    let mut config = Config::new();
    config.command = vec!["echo".to_string()];

    let runner = WatchRunner::new(config).unwrap();

    match runner.handle_input().await {
        Ok(should_exit) => {
            println!("Success! should_exit = {}", should_exit);
        }
        Err(e) => {
            println!("Error: {}", e);
        }
    }
}
