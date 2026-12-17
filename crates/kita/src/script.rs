use std::{cell::RefCell, path::Path, rc::Rc};

pub fn run(path: &Path) -> mlua::Result<Manifest> {
    let lua = mlua::Lua::new();

    let kita = lua.create_table()?;

    let includes = Rc::new(RefCell::new(Vec::new()));
    let ignores = Rc::new(RefCell::new(Vec::new()));

    let include = lua.create_function({
        let includes = Rc::clone(&includes);
        move |_, (path, options): (String, Option<mlua::Table>)| {
            let to = match options {
                Some(options) => options.get("to")?,
                None => None,
            };
            let include = Include::new(path, to);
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

    lua.globals().set("kita", kita)?;

    lua.load(path).exec()?;

    Ok(Manifest {
        includes: includes.take(),
        ignores: ignores.take(),
    })
}

#[derive(Debug)]
pub struct Manifest {
    pub includes: Vec<Include>,
    pub ignores: Vec<String>,
}

#[derive(Debug)]
pub struct Include {
    pub path: String,
    pub to: Option<String>,
}

impl Include {
    fn new(path: String, to: Option<String>) -> Self {
        Self { path, to }
    }
}
