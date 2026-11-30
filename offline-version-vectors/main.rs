type Clock = [u32; 2];

fn included(a: Clock, b: Clock) -> bool {
    a[0] <= b[0] && a[1] <= b[1]
}

fn join(a: Clock, b: Clock) -> Clock {
    [a[0].max(b[0]), a[1].max(b[1])]
}

#[derive(Debug, PartialEq)]
enum Relation {
    Equal,
    Before,
    After,
    Concurrent,
}

fn compare(a: Clock, b: Clock) -> Relation {
    match (included(a, b), included(b, a)) {
        (true, true) => Relation::Equal,
        (true, false) => Relation::Before,
        (false, true) => Relation::After,
        (false, false) => Relation::Concurrent,
    }
}

fn main() {
    let original = [1, 0];
    let phone = [3, 0];
    let laptop = [1, 1];
    assert_eq!(compare(original, phone), Relation::Before);
    assert_eq!(compare(phone, laptop), Relation::Concurrent);
    assert!(phone > laptop); // Arrays use lexicographic order.
    let context = join(phone, laptop);
    assert_eq!(context, [3, 1]);
    let resolved = [context[0].checked_add(1).unwrap(), context[1]];
    assert_eq!(resolved, [4, 1]);
    assert_eq!(compare(resolved, laptop), Relation::After);
    assert_eq!(compare(resolved, phone), Relation::After);
    assert_eq!(compare(resolved, resolved), Relation::Equal);
    assert_eq!(join(context, laptop), context);
}
