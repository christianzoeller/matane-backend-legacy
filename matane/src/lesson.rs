use serde::{Deserialize, Serialize};

/// A lesson is a non-interactive display of information about a specific
/// subject.
#[derive(Serialize, Deserialize)]
pub struct Lesson {
    pub id: u32,
    pub subject: String,
    pub headers: Vec<Header>,
    pub paragraphs: Vec<Paragraph>,
    pub examples: Vec<Example>,
}

#[derive(Serialize, Deserialize)]
pub struct LessonOverview {
    pub id: u32,
    pub subject: String,
}

#[derive(Serialize, Deserialize)]
pub struct Header {
    pub order: u8,
    pub text: String,
    pub size: HeaderSize,
}

#[derive(Serialize, Deserialize)]
pub struct Paragraph {
    pub order: u8,
    pub tagged_text: TaggedText,
}

#[derive(Serialize, Deserialize)]
pub struct Example {
    pub order: u8,
    pub tagged_text: TaggedText,
}

#[derive(Serialize, Deserialize)]
pub enum HeaderSize {
    H1,
    H2,
    H3,
    H4,
    H5,
    H6,
}

#[derive(Serialize, Deserialize)]
pub struct TaggedText {
    pub text: String,
    pub tags: Vec<Tag>,
}

/// A tag contains information about a specific part of the text.
///
/// For example, a tag can be used to mark a word as a link, or to show that
/// there is further information about a specific word.
///
/// The tag does not need to have a name, since applications should be able
/// to handle the tag based on its type and its URL. Note that the URL is
/// nullable, since tags can also be used for styling purposes only.
#[derive(Serialize, Deserialize)]
pub struct Tag {
    pub tag_type: TagType,
    pub uri: Option<String>,

    /// The start offset of the tag in the text. Inclusive.
    pub start: usize,

    /// The end offset of the tag in the text. Exclusive.
    pub end: usize,
}

#[derive(Serialize, Deserialize)]
pub enum TagType {
    /// The text should be emphasized in some way. Usually, the text is not
    /// interactive.
    Emphasis,

    /// The text represents information that is new to the user. Usually,
    /// this is not interactive.
    NewContent,

    /// There is more information about the tagged text. Therefore, text
    /// with this tag should be interactive, allowing the user to get the
    /// additional information.
    MoreInfo,

    /// The tagged text is a link. This is different to [`TagType::MoreInfo`]
    /// in the way that the additional information about this text is either
    /// not directly related to this [`Lesson`] or simply too much to be shown
    /// in the same context.
    Link,
}
