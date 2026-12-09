pub struct CreateNoteAction;

impl CreateNoteAction {
    pub async fn handle(&self, actor: &Actor, title: &str) -> Result<Note, NotesError> {
        self.ensure_title(title)?;
        todo!()
    }

    fn ensure_title(&self, title: &str) -> Result<(), NotesError> {
        todo!()
    }
}

impl Default for CreateNoteAction {
    fn default() -> Self {
        Self
    }
}

pub struct NoteHelper;

impl NoteHelper {
    pub fn anything(&self) {}
}
