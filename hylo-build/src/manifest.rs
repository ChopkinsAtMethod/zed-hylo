use std::{collections::BTreeMap, fs, path::Path};

use serde::Deserialize;

use crate::BuildResult;

#[derive(Deserialize)]
struct Manifest {
    package: Package,
}

#[derive(Deserialize)]
struct Package {
    metadata: Metadata,
}

#[derive(Deserialize)]
struct Metadata {
    hylo: Project,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Project {
    pub binaries: BTreeMap<String, String>,
    pub modules: BTreeMap<String, Module>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub(crate) struct Module {
    pub sources: Vec<String>,
    #[serde(default)]
    pub imports: Vec<String>,
    #[serde(default)]
    pub c_sources: Vec<String>,
}

#[derive(PartialEq)]
enum Visit {
    Visiting,
    Complete,
}

impl Project {
    pub fn read(path: &Path) -> BuildResult<Self> {
        let manifest: Manifest = toml::from_str(&fs::read_to_string(path)?)
            .map_err(|error| format!("{} [package.metadata.hylo]: {error}", path.display()))?;
        let project = manifest.package.metadata.hylo;
        if project.binaries.is_empty() {
            return Err("[package.metadata.hylo.binaries] needs at least one Cargo binary".into());
        }
        for (name, module) in &project.modules {
            if name == "Hylo"
                || name.is_empty()
                || !name.bytes().enumerate().all(|(index, byte)| {
                    byte.is_ascii_alphabetic()
                        || byte == b'_'
                        || (index > 0 && byte.is_ascii_digit())
                })
            {
                return Err(format!("invalid Hylo module name {name:?}").into());
            }
            if module.sources.is_empty() {
                return Err(format!("Hylo module {name:?} has no sources").into());
            }
            for import in &module.imports {
                if !project.modules.contains_key(import) {
                    return Err(format!(
                        "Hylo module {name:?} imports undeclared module {import:?}"
                    )
                    .into());
                }
            }
        }
        for (binary, module) in &project.binaries {
            if !project.modules.contains_key(module) {
                return Err(format!(
                    "Cargo binary {binary:?} names undeclared Hylo module {module:?}"
                )
                .into());
            }
        }
        Ok(project)
    }

    pub fn dependency_order<'a>(
        &'a self,
        roots: impl IntoIterator<Item = &'a str>,
    ) -> BuildResult<Vec<&'a str>> {
        let mut visited = BTreeMap::new();
        let mut order = Vec::new();
        for root in roots {
            self.visit(root, &mut visited, &mut order)?;
        }
        Ok(order)
    }

    fn visit<'a>(
        &'a self,
        name: &'a str,
        visited: &mut BTreeMap<&'a str, Visit>,
        order: &mut Vec<&'a str>,
    ) -> BuildResult<()> {
        match visited.get(name) {
            Some(Visit::Complete) => return Ok(()),
            Some(Visit::Visiting) => {
                return Err(format!("Hylo module dependency cycle reaches {name:?}").into());
            }
            None => {}
        }
        visited.insert(name, Visit::Visiting);
        for dependency in &self.modules[name].imports {
            self.visit(dependency, visited, order)?;
        }
        visited.insert(name, Visit::Complete);
        order.push(name);
        Ok(())
    }
}
