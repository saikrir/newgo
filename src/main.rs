use newgo::{WorkspaceMetaData, get_dev_ws_dir, get_meta_file, get_text_input, project_meta_data};

type ErrorStr = &'static str;

fn collect_project_meta_data() -> Result<WorkspaceMetaData, ErrorStr> {
    let ws_dir = get_dev_ws_dir()?;
    let project_ns = get_text_input("Please enter your project namespace: ", 3, 100)?;
    let ws_dir = ws_dir.to_str().unwrap();
    Ok(WorkspaceMetaData::new(ws_dir, &project_ns))
}

fn main() -> Result<(), &'static str> {
    println!("Welcome to NewGO Project Creator");
    let meta_data_file = get_meta_file()?;

    let workspace_meta_data = if meta_data_file.exists() {
        WorkspaceMetaData::try_from(meta_data_file.as_path())?
    } else {
        let ws = collect_project_meta_data()?;
        ws.save(&meta_data_file)?;
        ws
    };

    let meta_data = project_meta_data(&workspace_meta_data)?;
    println!("Project Directory {meta_data:?}");
    Ok(())
}
