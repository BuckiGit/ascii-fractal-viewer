/// Helper type to allow variable capturing for multiple `FnMut`-closures.
#[allow(dead_code)]
pub(crate) type Shared<T> = std::rc::Rc<std::sync::Mutex<T>>;

/// Creates a `Shared` variable
/// ```rust
/// pub(crate) type Shared<T> = std::rc::Rc<std::sync::Mutex<T>>;
/// ```
#[allow(dead_code)]
pub(crate) fn shared_from<T>(value: T) -> Shared<T> {
    return std::rc::Rc::new(std::sync::Mutex::new(value));
}

#[macro_export]
/// Helper macro to access a `Shared` variable
/// Expands to `value.lock().unwrap()`
macro_rules! to_mutex_guard {
    ($value: expr) => {
        $value.lock().unwrap()
    };
}

#[macro_export]
/// Helper macro to access a `Shared` variable
/// Expands to `(value.clone()).lock().unwrap()`
macro_rules! cloned_mutex_guard {
    ($value: expr) => {
        (($value.clone()).lock().unwrap())
    };
}

#[macro_export]
/// Helper macro to access a `Shared` variable
/// Expands to `(value.clone()).lock().unwrap().to_owned()`
macro_rules! cloned_mutex_owned {
    ($value: expr) => {
        (($value.clone()).lock().unwrap()).to_owned()
    };
}

#[macro_export]
/// Helper macro to access a `Shared` variable
/// Expands to `*(value.clone()).lock().unwrap()`
macro_rules! cloned_mutex_deref {
    ($value: expr) => {
        *(($value.clone()).lock().unwrap())
    };
}
