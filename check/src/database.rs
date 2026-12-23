use std::sync::Arc;

use anyhow::{Context, Result};
use ruff_db::Db as SourceDb;
use ruff_db::diagnostic::Diagnostic;
use ruff_db::files::{File, Files};
use ruff_db::system::{OsSystem, System, SystemPath, SystemPathBuf};
use ruff_db::vendored::VendoredFileSystem;
use ruff_python_ast::PythonVersion;
use ty_module_resolver::{Db as ModuleResolverDb, SearchPathSettings};
use ty_python_core::platform::PythonPlatform;
use ty_python_core::program::{FallibleStrategy, Program, ProgramSettings};
use ty_python_core::{Db as PythonCoreDb, ProgramFile};
use ty_python_semantic::dependency::DependencyMetadata;
use ty_python_semantic::lint::{LintRegistry, RuleSelection};
use ty_python_semantic::{
    AnalysisSettings, Db as SemanticDb, PythonVersionWithSource, check_file_unwrap,
    default_lint_registry,
};
use ty_site_packages::PythonVersionSource;

/// The version of Python that RustPython implements.
const PYTHON_VERSION: PythonVersion = PythonVersion::PY314;

#[salsa::db]
#[derive(Clone)]
pub struct Database {
    files: Arc<Files>,
    system: OsSystem,
    root: SystemPathBuf,
    settings: Arc<Settings>,
    storage: salsa::Storage<Self>,
}

struct Settings {
    program: ProgramSettings,
    rules: RuleSelection,
    analysis: AnalysisSettings,
}

impl Database {
    pub fn new(root: &SystemPath, search_paths: Vec<SystemPathBuf>) -> Result<Self> {
        let system = OsSystem::new(root);
        let search_paths = SearchPathSettings::new(search_paths)
            .to_search_paths(&system, ty_vendored::file_system(), &FallibleStrategy)
            .context("failed to set up the module search paths")?;

        let settings = Settings {
            program: ProgramSettings {
                python_version: PythonVersionWithSource {
                    version: PYTHON_VERSION,
                    source: PythonVersionSource::default(),
                },
                python_platform: PythonPlatform::All,
                search_paths,
                python_environment: Ok(None),
            },
            rules: RuleSelection::from_registry(default_lint_registry()),
            analysis: AnalysisSettings::default(),
        };
        let db = Self {
            files: Arc::default(),
            system,
            root: root.to_owned(),
            settings: Arc::new(settings),
            storage: salsa::Storage::default(),
        };
        db.settings
            .program
            .search_paths
            .try_register_static_roots(&db);
        Ok(db)
    }
}

#[salsa::db]
impl salsa::Database for Database {}

#[salsa::db]
impl SourceDb for Database {
    fn vendored(&self) -> &VendoredFileSystem {
        ty_vendored::file_system()
    }

    fn system(&self) -> &dyn System {
        &self.system
    }

    fn files(&self) -> &Files {
        &self.files
    }
}

#[salsa::db]
impl ModuleResolverDb for Database {}

#[salsa::db]
impl PythonCoreDb for Database {
    fn should_check_file(&self, file: File) -> bool {
        !file.path(self).is_vendored_path()
    }
}

#[salsa::db]
impl SemanticDb for Database {
    fn check_file(&self, file: File) -> Vec<Diagnostic> {
        check_file_unwrap(self, self.program_file(file))
    }

    fn program_file(&self, file: File) -> ProgramFile<'_> {
        Program::from_settings(self, &self.settings.program).program_file(self, file)
    }

    fn project_root(&self, _file: File) -> &SystemPath {
        &self.root
    }

    fn python_version_with_source(&self, _file: File) -> &PythonVersionWithSource {
        &self.settings.program.python_version
    }

    fn rule_selection(&self, _file: File) -> &RuleSelection {
        &self.settings.rules
    }

    fn lint_registry(&self) -> &LintRegistry {
        default_lint_registry()
    }

    fn analysis_settings(&self, _file: File) -> &AnalysisSettings {
        &self.settings.analysis
    }

    fn dependency_metadata(&self, _file: File) -> Option<&DependencyMetadata> {
        None
    }

    fn verbose(&self) -> bool {
        false
    }

    fn is_open_file(&self, _file: File) -> bool {
        false
    }

    fn dyn_clone(&self) -> Box<dyn SemanticDb> {
        Box::new(self.clone())
    }
}
