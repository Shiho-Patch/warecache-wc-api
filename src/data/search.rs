/// Searching functions inside cache
/// Use search type S to return a vector of type V
pub trait FuzzySearch<S: ?Sized, V> {
    fn search( self: &Self, query: &S ) -> Vec<V>;
}