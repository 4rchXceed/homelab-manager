#[macro_export]
macro_rules! sql {
    ($file:expr) => {
        include_str!(concat!(
            "../../../ressources/turso/queries/",
            stringify!($file),
            ".sql"
        ))
    };
    ($folder:expr=>$file:expr) => {
        include_str!(concat!(
            "../../../ressources/turso/queries/",
            concat!(stringify!($folder), "/", stringify!($file)),
            ".sql"
        ))
    };
}
