use log::Level;

pub(crate) fn emit(level: Level, message: &str) {
    crate::testing::record_log(level, message);
}
