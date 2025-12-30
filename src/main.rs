use regex::Regex;
use std::env;
use std::fs;
use std::fs::File;
use std::io::Write;

fn main() {
    let args: Vec<String> = env::args().collect();
    let layout: &str = args.get(1).unwrap();

    match layout {
        "1080_project_extend" => set_display_layout("1920x1080", false),
        "1080_project_mirror" => set_display_layout("1920x1080", true),
        "1080_monitor_extend" => set_display_layout("1920x1080", false),
        "1080_monitor_mirror" => set_display_layout("1920x1080", true),
        "help" => print_help(),
        _ => invalid_command(),
    }
}

fn set_display_layout(resolution: &str, mirror: bool) {
    let replacement_str = build_replacement_string(resolution, mirror);

    let path: String = get_path();
    let new_contents = read_and_replace_str(&replacement_str, &path);
    save_changes(path, new_contents);
}

fn read_and_replace_str(replacement_str: &str, path: &str) -> String {
    let contents_result = fs::read_to_string(path);
    if contents_result.is_err() {
        panic!("Could not read {}", path);
    }
    let contents = contents_result.unwrap();
    let re = Regex::new("monitor=HDMI-A-1,.*\n").unwrap();
    let new_contents = re.replace(&contents, replacement_str);
    new_contents.to_string()
}

fn save_changes(path: String, new_contents: String) {
    let file_result = File::create(&path);
    if file_result.is_err() {
        panic!(
            "Could not open file {}. {}",
            path,
            file_result.as_ref().err().unwrap()
        );
    }
    let mut file = file_result.unwrap();
    let result = file.write_all(new_contents.as_bytes());
    if result.is_err() {
        panic!("Could not write to {}. {}", path, result.err().unwrap());
    }
}

fn build_replacement_string(resolution: &str, mirror: bool) -> String {
    let mut replacement_str = format!("monitor=HDMI-A-1,{resolution}@60,auto,1");
    if mirror {
        replacement_str.push_str(",mirror,eDP-1");
    }
    replacement_str.push_str("\n");
    replacement_str
}

fn get_path() -> String {
    let path: String;

    match env::home_dir() {
        Some(home) => path = format!("{}/.config/hypr/hyprland.conf", home.display()),
        None => panic!("Impossible to get your home dir!"),
    }

    return path;
}

fn print_help() {
    print!(
        "Arguments:
        1080_project_extend
        1080_project_mirror
        1080_monitor_extend
        1080_monitor_mirror
        
        Example: set_display 1080_project_mirror"
    );
}

fn invalid_command() {
    print!("Invalid command. Please run 'display_layout help' to see a list of valid commands");
}
