use chrono::Local;

pub fn format_timestamp(template: &str) -> String {
    let now = Local::now();
    now.format(template).to_string()
}