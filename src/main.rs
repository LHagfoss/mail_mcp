#[tokio::main]
async fn main() -> anyhow::Result<()> {
    mail_mcp::serve().await
}
