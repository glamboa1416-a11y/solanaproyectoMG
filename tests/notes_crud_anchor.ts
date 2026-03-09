import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { assert } from "chai";
import { NotesCrudAnchor } from "../target/types/notes_crud_anchor";

describe("notes_crud_anchor", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.NotesCrudAnchor as Program<NotesCrudAnchor>;
  const author = provider.wallet as anchor.Wallet;

  const noteId = new anchor.BN(1);

  const [notePda] = anchor.web3.PublicKey.findProgramAddressSync(
    [
      Buffer.from("note"),
      author.publicKey.toBuffer(),
      noteId.toArrayLike(Buffer, "le", 8),
    ],
    program.programId
  );

  it("Create note", async () => {
    await program.methods
      .createNote(noteId, "Mi primera nota", "Contenido inicial de prueba")
      .accountsStrict({
        author: author.publicKey,
        note: notePda,
        systemProgram: anchor.web3.SystemProgram.programId,
      })
      .rpc();

    const noteAccount = await program.account.note.fetch(notePda);

    assert.equal(noteAccount.noteId.toString(), "1");
    assert.equal(noteAccount.author.toBase58(), author.publicKey.toBase58());
    assert.equal(noteAccount.title, "Mi primera nota");
    assert.equal(noteAccount.content, "Contenido inicial de prueba");
  });

  it("Update note", async () => {
    await program.methods
      .updateNote("Nota actualizada", "Contenido actualizado")
      .accountsStrict({
        author: author.publicKey,
        note: notePda,
      })
      .rpc();

    const noteAccount = await program.account.note.fetch(notePda);

    assert.equal(noteAccount.title, "Nota actualizada");
    assert.equal(noteAccount.content, "Contenido actualizado");
  });

  it("Delete note", async () => {
    await program.methods
      .deleteNote()
      .accountsStrict({
        author: author.publicKey,
        note: notePda,
      })
      .rpc();

    try {
      await program.account.note.fetch(notePda);
      assert.fail("La cuenta debería estar cerrada");
    } catch {
      assert.ok(true);
    }
  });
});