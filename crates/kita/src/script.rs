use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
};

use mlua::ErrorContext;

pub fn run(path: &Path) -> mlua::Result<Manifest> {
    let lua = mlua::Lua::new();

    let kita = lua.create_table()?;

    let includes = Rc::new(RefCell::new(Vec::new()));
    let ignores = Rc::new(RefCell::new(Vec::new()));

    let include = lua.create_function({
        let includes = Rc::clone(&includes);
        move |_, (path, options): (String, Option<mlua::Table>)| {
            let (from, to) = match options {
                Some(options) => (options.get("from")?, options.get("to")?),
                None => (None, None),
            };
            let include = Include::new(path, from, to);
            includes.borrow_mut().push(include);
            Ok(())
        }
    })?;
    kita.set("include", include)?;

    let ignore = lua.create_function({
        let ignores = Rc::clone(&ignores);
        move |_, path: String| {
            ignores.borrow_mut().push(path);
            Ok(())
        }
    })?;
    kita.set("ignore", ignore)?;

    lua.globals().set("kita", kita.clone())?;

    lua.load(path).exec()?;

    let base: Option<String> = kita
        .get("base")
        .context("kita.base must be a path (a string)")?;
    let script_dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let base = match base {
        Some(base) => script_dir.join(base),
        None => script_dir.to_path_buf(),
    };

    Ok(Manifest {
        base,
        includes: includes.take(),
        ignores: ignores.take(),
    })
}

#[derive(Debug)]
pub struct Manifest {
    pub base: PathBuf,
    pub includes: Vec<Include>,
    pub ignores: Vec<String>,
}

#[derive(Debug)]
pub struct Include {
    pub path: String,
    pub from: Option<String>,
    pub to: Option<String>,
}

impl Include {
    fn new(path: String, from: Option<String>, to: Option<String>) -> Self {
        Self { path, from, to }
    }
}
