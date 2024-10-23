use std::{fmt, fs};

use crate::database::lesson::LessonCollection;
use matane::lesson::Lesson;

pub struct TransientLessonCollection<'a> {
    lessons: Vec<&'a Lesson>,
}

type Result<T> = std::result::Result<T, TransientLessonCollectionError>;

#[derive(Debug, Clone)]
pub enum TransientLessonCollectionError {
    FailedToReadEnvironmentVariables,
    FailedToParseLessonFile,
}

impl fmt::Display for TransientLessonCollectionError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            TransientLessonCollectionError::FailedToReadEnvironmentVariables => {
                write!(f, "failed to read environment variables")
            }
            TransientLessonCollectionError::FailedToParseLessonFile => {
                write!(f, "failed to parse lesson file")
            }
        }
    }
}

impl<'a> TransientLessonCollection<'a> {
    pub fn new() -> Result<Self> {
        // Currently ok as we do not display the lessons
        let empty_lessons_box: Box<Vec<Lesson>> = Box::new(Vec::new());
        let static_empty_lessons = Box::leak(empty_lessons_box);
        let empty_lessons = static_empty_lessons.iter().map(|l| l).collect();
        return Ok(Self {
            lessons: empty_lessons,
        });

        if dotenvy::dotenv().is_err() {
            return Err(TransientLessonCollectionError::FailedToReadEnvironmentVariables);
        }

        let directory_path = match dotenvy::var("LESSON_DIRECTORY_PATH") {
            Ok(p) => p,
            Err(_) => return Err(TransientLessonCollectionError::FailedToReadEnvironmentVariables),
        };

        let parsed_lessons = parse_lessons(&directory_path);
        if parsed_lessons.is_none() {
            return Err(TransientLessonCollectionError::FailedToParseLessonFile);
        }

        let lessons_box = Box::new(parsed_lessons.unwrap());
        let static_lessons = Box::leak(lessons_box);
        let lessons = static_lessons.iter().map(|l| l).collect();

        Ok(Self { lessons })
    }
}

impl<'a> LessonCollection for TransientLessonCollection<'a> {
    fn get_by_id(&self, id: u32) -> Option<&Lesson> {
        match self.lessons.iter().find(|&l| l.id == id) {
            Some(l) => Some(l),
            None => None,
        }
    }

    fn get_all(&self) -> &Vec<&Lesson> {
        &self.lessons
    }
}

fn parse_lessons(directory_path: &str) -> Option<Vec<Lesson>> {
    let directory = match fs::read_dir(directory_path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("Failed to read directory {directory_path}: {e}");
            return None;
        }
    };

    let lessons: Vec<Lesson> = directory
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path().clone();
            let path_for_debug = path.display();
            if path.is_file() {
                let contents = match fs::read_to_string(entry.path()) {
                    Ok(s) => s,
                    Err(e) => {
                        eprintln!("Failed to read {path_for_debug}: {e}");
                        return None;
                    }
                };

                let lesson: Lesson = match serde_json::from_str(&contents) {
                    Ok(l) => l,
                    Err(e) => {
                        eprintln!("Failed to parse JSON: {e}");
                        return None;
                    }
                };

                Some(lesson)
            } else {
                None
            }
        })
        .collect();

    if lessons.is_empty() {
        return None;
    }

    Some(lessons)
}
