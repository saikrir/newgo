use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    str::FromStr,
};

use serde::{Deserialize, Serialize};

type ErrorStr = &'static str;

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkspaceMetaData {
    pub workspace_dir: String,
    pub default_namespace: String,
}

impl WorkspaceMetaData {
    pub fn new(ws_dir: &str, proj_ns: &str) -> Self {
        WorkspaceMetaData {
            workspace_dir: ws_dir.to_owned(),
            default_namespace: proj_ns.to_owned(),
        }
    }

    pub fn save(&self, meta_data_file_path: &Path) -> Result<(), ErrorStr> {
        let contents = serde_json::to_string(&self).map_err(|_| "failed to convert to json")?;
        fs::write(meta_data_file_path, contents).map_err(|_| ("failed to write to path"))?;
        Ok(())
    }
}

impl TryFrom<&Path> for WorkspaceMetaData {
    type Error = ErrorStr;
    fn try_from(json_file_path: &Path) -> Result<Self, Self::Error> {
        let json_str =
            fs::read_to_string(json_file_path).map_err(|_| "failed to read json file")?;
        let s: Self = serde_json::from_str(&json_str).map_err(|_| "failed to serialize")?;

        Ok(s)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ProjectMetaData {
    pub project_dir: String,
    pub project_namespace: String,
    pub project_name: String,
}

pub fn present_yes_no_option(prompt: &str) -> Result<bool, ErrorStr> {
    let mut yes_no_option = String::new();
    loop {
        print!("{prompt}");
        let _ = io::stdout().flush();
        yes_no_option.clear();
        let _ = io::stdin()
            .read_line(&mut yes_no_option)
            .map_err(|_| "failed to read input");

        let yes_no_option = yes_no_option.trim().to_uppercase();
        if yes_no_option.is_empty() {
            println!("Invalid input");
            continue;
        }
        return Ok(yes_no_option.chars().next().unwrap_or_default() == 'Y');
    }
}

pub fn get_text_input(prompt: &str, min: usize, max: usize) -> Result<String, ErrorStr> {
    let mut user_input = String::new();
    loop {
        print!("{prompt}");
        let _ = io::stdout().flush();
        user_input.clear();
        let _ = io::stdin()
            .read_line(&mut user_input)
            .map_err(|e| format!("failed to read input, {e}"));

        let user_input = user_input.trim().to_owned();

        if user_input.is_empty() || !user_input.is_ascii() {
            println!("invalid input, try again!");
            continue;
        }

        if user_input.len() < min {
            println!("input needs to atleast {min} length, try again!");
            continue;
        }

        if user_input.len() > max {
            println!("input needs to be atmost {max} length, try again!");
            continue;
        }
        return Ok(user_input);
    }
}

pub fn get_meta_file() -> Result<PathBuf, ErrorStr> {
    env::home_dir()
        .map(|f| f.join(".mod_info.json"))
        .ok_or("File does not exist")
}

pub fn project_meta_data(workspace: &WorkspaceMetaData) -> Result<ProjectMetaData, ErrorStr> {
    let mut ws_dir = PathBuf::from_str(&workspace.workspace_dir).unwrap();
    loop {
        let project_name = get_text_input("Please enter project name: ", 3, 25)?;
        let prj_path = ws_dir.join(&project_name);
        if prj_path.exists() {
            println!("Project dir exists {prj_path:?}");
            if present_yes_no_option(
                "would you like to use a different Project directory (Y/N) ? ",
            )? {
                ws_dir = get_dev_ws_dir()?;
            }
            continue;
        }
        let project_dir = ws_dir.join(&project_name).to_string_lossy().into_owned();
        let project_namespace = format!("{}/{}", workspace.default_namespace, &project_name);

        return Ok(ProjectMetaData {
            project_dir,
            project_namespace,
            project_name,
        });
    }
}

pub fn get_dev_ws_dir() -> Result<PathBuf, ErrorStr> {
    loop {
        let dev_dir = get_text_input("Please enter workspace directory: ", 4, 100)?;
        let p = PathBuf::from_str(&dev_dir);
        match &p {
            Ok(v) => {
                if !v.exists() {
                    println!("Path does not exist");
                    continue;
                }
            }
            Err(e) => {
                println!("Path could not be found {e:#?}");
                continue;
            }
        }
        return Ok(p.unwrap());
    }
}
