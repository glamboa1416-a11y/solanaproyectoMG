use anchor_lang::prelude::*;

declare_id!("DjYgTpawpx7Zs7bgGZ1RP6YLpBFADdZCxHbDAV9CnYJ8");

#[program]
pub mod notes_crud_anchor {
    use super::*;

    pub fn create_note(
        ctx: Context<CreateNote>,
        note_id: u64,
        title: String,
        content: String,
    ) -> Result<()> {
        require!(title.as_bytes().len() <= Note::MAX_TITLE_LEN, NoteError::TitleTooLong);
        require!(content.as_bytes().len() <= Note::MAX_CONTENT_LEN, NoteError::ContentTooLong);

        let note = &mut ctx.accounts.note;
        let author = &ctx.accounts.author;

        note.note_id = note_id;
        note.author = author.key();
        note.title = title;
        note.content = content;
        note.created_at = Clock::get()?.unix_timestamp;
        note.updated_at = Clock::get()?.unix_timestamp;
        note.bump = ctx.bumps.note;

        Ok(())
    }

    pub fn update_note(
        ctx: Context<UpdateNote>,
        new_title: String,
        new_content: String,
    ) -> Result<()> {
        require!(new_title.as_bytes().len() <= Note::MAX_TITLE_LEN, NoteError::TitleTooLong);
        require!(new_content.as_bytes().len() <= Note::MAX_CONTENT_LEN, NoteError::ContentTooLong);

        let note = &mut ctx.accounts.note;

        note.title = new_title;
        note.content = new_content;
        note.updated_at = Clock::get()?.unix_timestamp;

        Ok(())
    }

    pub fn delete_note(_ctx: Context<DeleteNote>) -> Result<()> {
    Ok(())
}
}

#[derive(Accounts)]
#[instruction(note_id: u64)]
pub struct CreateNote<'info> {
    #[account(mut)]
    pub author: Signer<'info>,

    #[account(
        init,
        payer = author,
        space = 8 + Note::INIT_SPACE,
        seeds = [b"note", author.key().as_ref(), &note_id.to_le_bytes()],
        bump
    )]
    pub note: Account<'info, Note>,

    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct UpdateNote<'info> {
    #[account(mut)]
    pub author: Signer<'info>,

    #[account(
        mut,
        has_one = author @ NoteError::Unauthorized,
        seeds = [b"note", author.key().as_ref(), &note.note_id.to_le_bytes()],
        bump = note.bump
    )]
    pub note: Account<'info, Note>,
}

#[derive(Accounts)]
pub struct DeleteNote<'info> {
    #[account(mut)]
    pub author: Signer<'info>,

    #[account(
        mut,
        has_one = author @ NoteError::Unauthorized,
        seeds = [b"note", author.key().as_ref(), &note.note_id.to_le_bytes()],
        bump = note.bump,
        close = author
    )]
    pub note: Account<'info, Note>,
}

#[account]
pub struct Note {
    pub note_id: u64,         // 8
    pub author: Pubkey,       // 32
    pub title: String,        // 4 + N
    pub content: String,      // 4 + N
    pub created_at: i64,      // 8
    pub updated_at: i64,      // 8
    pub bump: u8,             // 1
}

impl Note {
    pub const MAX_TITLE_LEN: usize = 100;
    pub const MAX_CONTENT_LEN: usize = 500;

    // Espacio total de la cuenta (sin discriminator)
    pub const INIT_SPACE: usize =
        8 + // note_id
        32 + // author
        (4 + Self::MAX_TITLE_LEN) + // title
        (4 + Self::MAX_CONTENT_LEN) + // content
        8 + // created_at
        8 + // updated_at
        1; // bump
}

#[error_code]
pub enum NoteError {
    #[msg("No autorizado para modificar esta nota.")]
    Unauthorized,
    #[msg("El título excede la longitud máxima permitida.")]
    TitleTooLong,
    #[msg("El contenido excede la longitud máxima permitida.")]
    ContentTooLong,
}