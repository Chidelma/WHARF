use sluice_archives::ReadTree;

pub struct NamedTree {
    pub name: String,
    pub tree: Box<dyn ReadTree>,
}
