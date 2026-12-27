/// makes the list of widgets that `Row`, `Column` and `Stack` take, so widgets of different
/// kinds fit in one list
#[macro_export]
macro_rules! children {
    ($($child:expr),* $(,)?) => {
        vec![
            $(
                Box::new($child) as Box<dyn $crate::Widget>
            ),*
        ]
    };
}

/// makes the list of shapes that `Canvas::shapes` takes, so shapes of different kinds fit in
/// one list
#[macro_export]
macro_rules! shapes {
    ($($shape:expr),* $(,)?) => {
        vec![
            $(
                Box::new($shape) as Box<dyn $crate::Shape>
            ),*
        ]
    };
}

/// makes a list of d-bus arguments from plain values, like `arguments!["hello", 5]`
#[macro_export]
macro_rules! arguments {
    ($($argument:expr),* $(,)?) => {
        vec![
            $(
                $crate::Argument::from($argument)
            ),*
        ]
    };
}
