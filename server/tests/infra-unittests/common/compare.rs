pub fn do_vecs_match<T>(a: &Vec<T>, b: &Vec<T>) -> bool
where
    T: std::fmt::Debug + PartialEq + Ord + Clone,
{
    let mut a = a.clone();
    let mut b = b.clone();

    a.sort();
    b.sort();

    a == b
}
