use regex::Regex;
use std::env;
use std::fs;
use std::fs::File;
use std::io::Write;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        invalid_command();
        return;
    }

    let layout: &str = args.get(1).unwrap();

    match layout {
        "720_extend" => set_display_layout("1280x720", false),
        "720_mirror" => set_display_layout("1280x720", true),
        "1080_extend" => set_display_layout("1920x1080", false),
        "1080_mirror" => set_display_layout("1920x1080", true),
        "1440_extend" => set_display_layout("2560x1440", false),
        "1440_mirror" => set_display_layout("2560x1440", true),
        "4k_extend" => set_display_layout("4096x2160", false),
        "4k_mirror" => set_display_layout("4096x2160", true),
        "help" => print_help(),
        _ => invalid_command(),
    }
}

fn set_display_layout(resolution: &str, mirror: bool) {
    let replacement_str = build_replacement_string(resolution, mirror);

    let path: String = get_path();
    let new_contents = read_and_replace_config(&replacement_str, &path);
    save_changes(path, new_contents);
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

    path
}

fn read_and_replace_config(replacement_str: &str, path: &str) -> String {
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

fn print_help() {
    print!(
        "Arguments:
        720_extend
        720_mirror
        1080_extend
        1080_mirror
        1440_extend
        1440_mirror
        4k_extend
        4k_mirror
        
        Example: set_display 1080_mirror"
    );
}

fn invalid_command() {
    print!("Invalid command. Please run 'display_layout help' to see a list of valid commands");
}
