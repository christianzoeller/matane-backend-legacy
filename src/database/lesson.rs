use matane::lesson::Lesson;

use self::transient::TransientLessonCollection;

mod transient;

pub trait LessonCollection {
    fn get_by_id(&self, id: u32) -> Option<&Lesson>;

    fn get_all(&self) -> &Vec<&Lesson>;
}

pub type LessonCollectionPtr = Box<dyn LessonCollection + Send + Sync>;

#[derive(Debug, Clone)]
pub struct LessonCollectionError;

type Result<T> = std::result::Result<T, LessonCollectionError>;

pub fn new_lesson_collection() -> Result<LessonCollectionPtr> {
    match TransientLessonCollection::new() {
        Ok(collection) => Ok(Box::new(collection)),
        Err(e) => {
            println!("Failed to create lesson collection: {:?}", e);
            Err(LessonCollectionError)
        }
    }
}
