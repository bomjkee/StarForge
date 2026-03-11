use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Контейнер внедрения зависимостей (Dependency Injection Container).
///
/// Хранит сервисы (объекты-службы) по их типу. Модули регистрируют
/// свои сервисы здесь, а другие модули получают их из контейнера,
/// вместо того чтобы создавать вручную.
///
/// Поддерживает два времени жизни:
/// - Singleton (одиночка): один экземпляр на всё приложение
/// - Transient (временный): новый экземпляр при каждом запросе
#[derive(Default)]
pub struct ServiceContainer {
    /// Хранилище singleton-сервисов: один объект на тип.
    singletons: HashMap<TypeId, Arc<dyn Any + Send + Sync>>,

    /// Хранилище фабрик для transient-сервисов: функция, создающая новый объект.
    factories: HashMap<TypeId, Arc<dyn Fn() -> Box<dyn Any + Send + Sync> + Send + Sync>>,

    /// Журнал операций контейнера — для тестов и отладки.
    pub log: Arc<Mutex<Vec<String>>>,
}

impl ServiceContainer {
    pub fn new() -> Self {
        Self {
            singletons: HashMap::new(),
            factories: HashMap::new(),
            log: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Регистрирует singleton-сервис (один экземпляр на всё время жизни приложения).
    pub fn register_singleton<T: Any + Send + Sync>(&mut self, service: T) {
        let type_name = std::any::type_name::<T>();
        self.log
            .lock()
            .unwrap()
            .push(format!("[Container] Зарегистрирован singleton: {}", type_name));
        self.singletons
            .insert(TypeId::of::<T>(), Arc::new(service));
    }

    /// Регистрирует фабрику для transient-сервиса (новый экземпляр при каждом запросе).
    pub fn register_transient<T: Any + Send + Sync + 'static>(
        &mut self,
        factory: impl Fn() -> T + Send + Sync + 'static,
    ) {
        let type_name = std::any::type_name::<T>();
        self.log
            .lock()
            .unwrap()
            .push(format!("[Container] Зарегистрирована фабрика transient: {}", type_name));
        self.factories.insert(
            TypeId::of::<T>(),
            Arc::new(move || Box::new(factory()) as Box<dyn Any + Send + Sync>),
        );
    }

    /// Получает ссылку на singleton-сервис из контейнера.
    /// Возвращает None, если сервис не зарегистрирован.
    pub fn get_singleton<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
        let type_name = std::any::type_name::<T>();
        let result = self
            .singletons
            .get(&TypeId::of::<T>())
            .and_then(|arc| arc.clone().downcast::<T>().ok());
        if result.is_some() {
            self.log
                .lock()
                .unwrap()
                .push(format!("[Container] Выдан singleton: {}", type_name));
        }
        result
    }

    /// Создаёт новый экземпляр transient-сервиса через его фабрику.
    /// Каждый вызов возвращает НОВЫЙ объект.
    pub fn resolve_transient<T: Any + Send + Sync>(&self) -> Option<T> {
        let type_name = std::any::type_name::<T>();
        let result = self.factories.get(&TypeId::of::<T>()).and_then(|factory| {
            let boxed = factory();
            boxed.downcast::<T>().ok().map(|b| *b)
        });
        if result.is_some() {
            self.log
                .lock()
                .unwrap()
                .push(format!("[Container] Создан transient: {}", type_name));
        }
        result
    }

    /// Проверяет, зарегистрирован ли singleton данного типа.
    pub fn has_singleton<T: Any + Send + Sync>(&self) -> bool {
        self.singletons.contains_key(&TypeId::of::<T>())
    }

    /// Возвращает копию журнала операций контейнера.
    pub fn get_log(&self) -> Vec<String> {
        self.log.lock().unwrap().clone()
    }
}
