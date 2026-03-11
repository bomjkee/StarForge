use std::collections::HashMap;
use std::fs;

use serde::Deserialize;

use super::container::ServiceContainer;
use super::module_trait::Module;
use super::resolver::{self, ModuleInfo};

/// Текущая версия контракта модулей, поддерживаемая ядром.
const SUPPORTED_CONTRACT_VERSION: u32 = 1;

/// Конфигурация приложения, загружаемая из файла modules.toml.
#[derive(Deserialize, Debug)]
pub struct AppConfig {
    /// Список имён модулей, которые нужно загрузить.
    pub modules: Vec<String>,
}

/// Ядро приложения.
///
/// Управляет жизненным циклом модулей:
/// 1. Читает конфигурацию (какие модули нужны).
/// 2. Проверяет совместимость версий.
/// 3. Строит порядок запуска (топологическая сортировка).
/// 4. Регистрирует сервисы модулей в DI-контейнере.
/// 5. Инициализирует модули в правильном порядке.
pub struct Application {
    /// Зарегистрированные модули (ещё не запущены).
    modules: HashMap<String, Box<dyn Module>>,

    /// DI-контейнер, доступный всем модулям.
    pub container: ServiceContainer,

    /// Журнал запуска — какие модули в каком порядке запущены.
    pub startup_log: Vec<String>,
}

impl Application {
    pub fn new() -> Self {
        Self {
            modules: HashMap::new(),
            container: ServiceContainer::new(),
            startup_log: Vec::new(),
        }
    }

    /// Добавляет модуль в реестр приложения.
    /// Обратите внимание: здесь модуль ещё НЕ запущен.
    pub fn register_module(&mut self, module: Box<dyn Module>) {
        let name = module.name().to_string();
        self.modules.insert(name, module);
    }

    /// Загружает конфигурацию из файла.
    pub fn load_config(path: &str) -> Result<AppConfig, String> {
        let content =
            fs::read_to_string(path).map_err(|e| format!("Не удалось прочитать {}: {}", path, e))?;
        toml::from_str(&content).map_err(|e| format!("Ошибка разбора {}: {}", path, e))
    }

    /// Запускает приложение: проверяет модули, строит порядок, регистрирует и инициализирует.
    ///
    /// Принимает список имён модулей, которые должны быть запущены.
    /// Если передан пустой список, запускает все зарегистрированные модули.
    pub fn run(&mut self, requested_modules: &[String]) -> Result<(), String> {
        // Определяем, какие модули запускать.
        let module_names: Vec<String> = if requested_modules.is_empty() {
            self.modules.keys().cloned().collect()
        } else {
            requested_modules.to_vec()
        };

        // Проверяем, что все запрошенные модули зарегистрированы.
        for name in &module_names {
            if !self.modules.contains_key(name) {
                return Err(format!(
                    "Ошибка: модуль '{}' указан в конфигурации, но не зарегистрирован в приложении.\n\
                     Решение: убедитесь, что модуль '{}' добавлен через register_module().",
                    name, name
                ));
            }
        }

        // Проверяем совместимость версий контракта.
        for name in &module_names {
            let module = &self.modules[name];
            let version = module.contract_version();
            if version != SUPPORTED_CONTRACT_VERSION {
                return Err(format!(
                    "Ошибка: модуль '{}' использует версию контракта {}, \
                     а ядро поддерживает версию {}.\n\
                     Решение: обновите модуль '{}' до совместимой версии.",
                    name, version, SUPPORTED_CONTRACT_VERSION, name
                ));
            }
        }

        // Строим информацию о зависимостях для резолвера.
        let module_infos: Vec<ModuleInfo> = module_names
            .iter()
            .map(|name| {
                let module = &self.modules[name];
                ModuleInfo {
                    name: name.clone(),
                    dependencies: module.dependencies().iter().map(|s| s.to_string()).collect(),
                }
            })
            .collect();

        // Строим порядок запуска (топологическая сортировка).
        let order = resolver::resolve_order(&module_infos).map_err(|e| e.to_string())?;

        println!("=== Порядок запуска модулей ===");
        for (i, name) in order.iter().enumerate() {
            println!("  {}. {}", i + 1, name);
        }
        println!();

        // Шаг 1: Регистрация служб всех модулей (в порядке зависимостей).
        println!("=== Регистрация служб ===");
        for name in &order {
            let module = self.modules.get(name.as_str()).unwrap();
            println!("  [{}] Регистрация служб...", name);
            module.register_services(&mut self.container);
            self.startup_log
                .push(format!("register:{}", name));
        }
        println!();

        // Шаг 2: Инициализация модулей (в порядке зависимостей).
        println!("=== Инициализация модулей ===");
        for name in &order {
            let module = self.modules.get(name.as_str()).unwrap();
            println!("  [{}] Инициализация...", name);
            module.init(&self.container);
            self.startup_log.push(format!("init:{}", name));
        }
        println!();

        println!("=== Все модули успешно запущены! ===");
        Ok(())
    }
}
