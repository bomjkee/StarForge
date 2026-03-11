use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;

/// Ошибки, которые могут возникнуть при разрешении зависимостей.
#[derive(Debug, Clone)]
pub enum ResolverError {
    /// Модуль зависит от другого модуля, которого нет в списке.
    MissingDependency {
        module: String,
        missing: String,
    },
    /// Зависимости образуют цикл (A -> B -> C -> A).
    CyclicDependency {
        cycle: Vec<String>,
    },
}

impl fmt::Display for ResolverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResolverError::MissingDependency { module, missing } => {
                write!(
                    f,
                    "Ошибка: модуль '{}' требует модуль '{}', но тот не найден.\n\
                     Решение: добавьте модуль '{}' в файл конфигурации modules.toml \
                     или уберите его из зависимостей модуля '{}'.",
                    module, missing, missing, module
                )
            }
            ResolverError::CyclicDependency { cycle } => {
                let chain = cycle.join(" -> ");
                write!(
                    f,
                    "Ошибка: обнаружена циклическая зависимость между модулями!\n\
                     Цепочка: {}\n\
                     Решение: уберите одну из зависимостей, чтобы разорвать цикл.",
                    chain
                )
            }
        }
    }
}

/// Информация о модуле для резолвера (имя + список зависимостей).
pub struct ModuleInfo {
    pub name: String,
    pub dependencies: Vec<String>,
}

/// Строит порядок запуска модулей с учётом зависимостей.
///
/// Использует алгоритм Кана (топологическая сортировка).
///
/// Как работает алгоритм:
/// 1. Считаем для каждого модуля, сколько у него зависимостей (входящие рёбра).
/// 2. Модули без зависимостей кладём в очередь — их можно запускать первыми.
/// 3. Берём модуль из очереди, добавляем в результат, и уменьшаем счётчик
///    зависимостей у всех, кто от него зависит.
/// 4. Если у какого-то модуля счётчик стал 0, добавляем его в очередь.
/// 5. Если в конце обработаны не все модули — значит, есть цикл.
pub fn resolve_order(modules: &[ModuleInfo]) -> Result<Vec<String>, ResolverError> {
    // Шаг 0: Собираем множество всех известных модулей.
    let known: HashSet<&str> = modules.iter().map(|m| m.name.as_str()).collect();

    // Шаг 1: Проверяем, что все зависимости существуют.
    for module in modules {
        for dep in &module.dependencies {
            if !known.contains(dep.as_str()) {
                return Err(ResolverError::MissingDependency {
                    module: module.name.clone(),
                    missing: dep.clone(),
                });
            }
        }
    }

    // Шаг 2: Строим граф зависимостей и считаем входящие рёбра.
    let mut in_degree: HashMap<&str, usize> = HashMap::new();
    let mut dependents: HashMap<&str, Vec<&str>> = HashMap::new();

    for module in modules {
        in_degree.entry(module.name.as_str()).or_insert(0);
        dependents.entry(module.name.as_str()).or_default();
        for dep in &module.dependencies {
            *in_degree.entry(module.name.as_str()).or_insert(0) += 1;
            dependents
                .entry(dep.as_str())
                .or_default()
                .push(module.name.as_str());
        }
    }

    // Шаг 3: Начинаем с модулей, у которых нет зависимостей.
    let mut queue: VecDeque<&str> = VecDeque::new();
    // Сортируем для детерминированного порядка
    let mut zero_degree: Vec<&str> = in_degree
        .iter()
        .filter(|(_, &deg)| deg == 0)
        .map(|(&name, _)| name)
        .collect();
    zero_degree.sort();
    for name in zero_degree {
        queue.push_back(name);
    }

    // Шаг 4: Обрабатываем очередь (алгоритм Кана).
    let mut order: Vec<String> = Vec::new();
    while let Some(current) = queue.pop_front() {
        order.push(current.to_string());
        if let Some(deps) = dependents.get(current) {
            let mut sorted_deps: Vec<&str> = deps.clone();
            sorted_deps.sort();
            for &dep in &sorted_deps {
                if let Some(deg) = in_degree.get_mut(dep) {
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push_back(dep);
                    }
                }
            }
        }
    }

    // Шаг 5: Если обработаны не все — есть цикл.
    if order.len() != modules.len() {
        // Находим модули, оставшиеся в цикле, для понятного сообщения.
        let in_order: HashSet<&str> = order.iter().map(|s| s.as_str()).collect();
        let cycle_members: Vec<String> = modules
            .iter()
            .filter(|m| !in_order.contains(m.name.as_str()))
            .map(|m| m.name.clone())
            .collect();

        // Восстанавливаем цепочку цикла для наглядности.
        let cycle = find_cycle(modules, &cycle_members);
        return Err(ResolverError::CyclicDependency { cycle });
    }

    Ok(order)
}

/// Находит конкретную цепочку цикла для понятного сообщения об ошибке.
fn find_cycle(modules: &[ModuleInfo], cycle_members: &[String]) -> Vec<String> {
    let member_set: HashSet<String> = cycle_members.iter().cloned().collect();
    let deps_map: HashMap<String, Vec<String>> = modules
        .iter()
        .map(|m| (m.name.clone(), m.dependencies.clone()))
        .collect();

    // Пытаемся построить цепочку от первого участника цикла.
    if let Some(start) = cycle_members.first() {
        let mut path = vec![start.clone()];
        let mut current = start.clone();
        let mut visited: HashSet<String> = HashSet::new();
        visited.insert(current.clone());

        loop {
            if let Some(deps) = deps_map.get(&current) {
                if let Some(next) = deps.iter().find(|d| member_set.contains(d.as_str())) {
                    path.push(next.clone());
                    if next == start || visited.contains(next) {
                        break;
                    }
                    visited.insert(next.clone());
                    current = next.clone();
                } else {
                    break;
                }
            } else {
                break;
            }
        }

        return path;
    }

    cycle_members.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_order() {
        let modules = vec![
            ModuleInfo {
                name: "a".into(),
                dependencies: vec![],
            },
            ModuleInfo {
                name: "b".into(),
                dependencies: vec!["a".into()],
            },
            ModuleInfo {
                name: "c".into(),
                dependencies: vec!["b".into()],
            },
        ];
        let order = resolve_order(&modules).unwrap();
        assert_eq!(order, vec!["a", "b", "c"]);
    }

    #[test]
    fn test_diamond_dependencies() {
        // a -> b, a -> c, b -> d, c -> d  =>  d, b, c, a или d, c, b, a
        let modules = vec![
            ModuleInfo {
                name: "d".into(),
                dependencies: vec![],
            },
            ModuleInfo {
                name: "b".into(),
                dependencies: vec!["d".into()],
            },
            ModuleInfo {
                name: "c".into(),
                dependencies: vec!["d".into()],
            },
            ModuleInfo {
                name: "a".into(),
                dependencies: vec!["b".into(), "c".into()],
            },
        ];
        let order = resolve_order(&modules).unwrap();
        // d должен быть первым, a — последним
        assert_eq!(order[0], "d");
        assert_eq!(order[3], "a");
        // b и c должны быть между d и a
        let b_pos = order.iter().position(|x| x == "b").unwrap();
        let c_pos = order.iter().position(|x| x == "c").unwrap();
        assert!(b_pos > 0 && b_pos < 3);
        assert!(c_pos > 0 && c_pos < 3);
    }

    #[test]
    fn test_no_dependencies() {
        let modules = vec![
            ModuleInfo {
                name: "x".into(),
                dependencies: vec![],
            },
            ModuleInfo {
                name: "y".into(),
                dependencies: vec![],
            },
        ];
        let order = resolve_order(&modules).unwrap();
        assert_eq!(order.len(), 2);
    }

    #[test]
    fn test_missing_dependency() {
        let modules = vec![ModuleInfo {
            name: "a".into(),
            dependencies: vec!["ghost".into()],
        }];
        let err = resolve_order(&modules).unwrap_err();
        match &err {
            ResolverError::MissingDependency { module, missing } => {
                assert_eq!(module, "a");
                assert_eq!(missing, "ghost");
            }
            _ => panic!("Ожидалась ошибка MissingDependency"),
        }
        let msg = err.to_string();
        assert!(msg.contains("ghost"));
        assert!(msg.contains("не найден"));
    }

    #[test]
    fn test_cyclic_dependency_two_modules() {
        let modules = vec![
            ModuleInfo {
                name: "a".into(),
                dependencies: vec!["b".into()],
            },
            ModuleInfo {
                name: "b".into(),
                dependencies: vec!["a".into()],
            },
        ];
        let err = resolve_order(&modules).unwrap_err();
        match &err {
            ResolverError::CyclicDependency { cycle } => {
                assert!(cycle.len() >= 2);
            }
            _ => panic!("Ожидалась ошибка CyclicDependency"),
        }
        let msg = err.to_string();
        assert!(msg.contains("цикл"));
    }

    #[test]
    fn test_cyclic_dependency_three_modules() {
        let modules = vec![
            ModuleInfo {
                name: "a".into(),
                dependencies: vec!["c".into()],
            },
            ModuleInfo {
                name: "b".into(),
                dependencies: vec!["a".into()],
            },
            ModuleInfo {
                name: "c".into(),
                dependencies: vec!["b".into()],
            },
        ];
        let err = resolve_order(&modules).unwrap_err();
        match &err {
            ResolverError::CyclicDependency { cycle } => {
                assert!(cycle.len() >= 3);
            }
            _ => panic!("Ожидалась ошибка CyclicDependency"),
        }
        let msg = err.to_string();
        assert!(msg.contains("цикл"));
    }

    #[test]
    fn test_complex_graph() {
        // logging (нет зависимостей)
        // database -> logging
        // validation -> logging
        // report -> database, logging
        // export -> database, report
        let modules = vec![
            ModuleInfo {
                name: "logging".into(),
                dependencies: vec![],
            },
            ModuleInfo {
                name: "database".into(),
                dependencies: vec!["logging".into()],
            },
            ModuleInfo {
                name: "validation".into(),
                dependencies: vec!["logging".into()],
            },
            ModuleInfo {
                name: "report".into(),
                dependencies: vec!["database".into(), "logging".into()],
            },
            ModuleInfo {
                name: "export".into(),
                dependencies: vec!["database".into(), "report".into()],
            },
        ];
        let order = resolve_order(&modules).unwrap();
        assert_eq!(order.len(), 5);

        let pos = |name: &str| order.iter().position(|x| x == name).unwrap();
        // logging должен быть перед всеми
        assert!(pos("logging") < pos("database"));
        assert!(pos("logging") < pos("validation"));
        assert!(pos("logging") < pos("report"));
        // database перед report и export
        assert!(pos("database") < pos("report"));
        assert!(pos("database") < pos("export"));
        // report перед export
        assert!(pos("report") < pos("export"));
    }

    #[test]
    fn test_missing_dependency_message_is_helpful() {
        let modules = vec![
            ModuleInfo {
                name: "report".into(),
                dependencies: vec!["database".into()],
            },
        ];
        let err = resolve_order(&modules).unwrap_err();
        let msg = err.to_string();
        // Сообщение должно содержать имя отсутствующего модуля и подсказку
        assert!(msg.contains("database"));
        assert!(msg.contains("report"));
        assert!(msg.contains("modules.toml"));
    }

    #[test]
    fn test_cyclic_dependency_message_is_helpful() {
        let modules = vec![
            ModuleInfo {
                name: "a".into(),
                dependencies: vec!["b".into()],
            },
            ModuleInfo {
                name: "b".into(),
                dependencies: vec!["a".into()],
            },
        ];
        let err = resolve_order(&modules).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("->"));
        assert!(msg.contains("разорвать цикл"));
    }
}
