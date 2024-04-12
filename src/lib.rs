pub mod controllers {
    pub mod api {
        pub mod authentication;
        pub mod kanji;
        pub mod lesson;
        pub mod vocabulary;
    }

    pub mod index;
    pub mod kanji;
    pub mod vocabulary;
}

pub mod database {
    pub mod authentication;
    pub mod kanji;
    pub mod lesson;
    pub mod vocabulary;
}

pub mod models {
    pub mod authentication;
    pub mod common;
    pub mod kanji;
    pub mod vocabulary;
}
