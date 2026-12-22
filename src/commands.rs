use super::*;
use clap::Parser;

#[derive(Parser)]
#[command(
    name = "mailctl",
    version,
    about = "Read and manage mail by account, folder and UID"
)]
enum Command {
    Accounts(cli::AccountsArgs),
    ListEmails(ListParams),
    ListFolders(ListFoldersParams),
    SearchEmails(SearchParams),
    ReadEmail(ReadParams),
    SendEmail(SendParams),
    ReplyEmail(ReplyParams),
    SetEmailFlags(MessageFlagParams),
    MoveEmail(MoveEmailParams),
    TrashEmail(TrashEmailParams),
    ListAttachments(ListAttachmentsParams),
    ReadAttachmentText(AttachmentTextParams),
    DownloadAttachment(DownloadAttachmentParams),
}
pub async fn run() -> anyhow::Result<()> {
    let command = Command::parse();
    if let Command::Accounts(args) = command {
        let cli = Cli {
            command: Some(cli::Command::Accounts(args)),
        };
        if let Some(message) = cli.dispatch()? {
            println!("{message}");
        }
        return Ok(());
    }
    let server = MailMcp::new(config::load_settings()?);
    let result = match command {
        Command::Accounts(_) => unreachable!(),
        Command::ListEmails(p) => server.list_emails(Parameters(p)).await?,
        Command::ListFolders(p) => server.list_folders(Parameters(p)).await?,
        Command::SearchEmails(p) => server.search_emails(Parameters(p)).await?,
        Command::ReadEmail(p) => server.read_email(Parameters(p)).await?,
        Command::SendEmail(p) => server.send_email(Parameters(p)).await?,
        Command::ReplyEmail(p) => server.reply_email(Parameters(p)).await?,
        Command::SetEmailFlags(p) => server.set_email_flags(Parameters(p)).await?,
        Command::MoveEmail(p) => server.move_email(Parameters(p)).await?,
        Command::TrashEmail(p) => server.trash_email(Parameters(p)).await?,
        Command::ListAttachments(p) => server.list_attachments(Parameters(p)).await?,
        Command::ReadAttachmentText(p) => server.read_attachment_text(Parameters(p)).await?,
        Command::DownloadAttachment(p) => server.download_attachment(Parameters(p)).await?,
    };
    let output = result
        .content
        .iter()
        .filter_map(|block| block.as_text())
        .map(|t| t.text.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    if result.is_error == Some(true) {
        anyhow::bail!("{output}")
    }
    println!("{output}");
    Ok(())
}
#[test]
fn command_surface() {
    use clap::CommandFactory;
    Command::command().debug_assert();
    assert!(
        matches!(Command::try_parse_from(["mailctl","trash-email","--uid","1"]),Ok(Command::TrashEmail(p)) if !p.confirm_move)
    );
}
