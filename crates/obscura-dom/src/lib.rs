#[macro_use]
extern crate html5ever;

pub mod tree;
pub mod tree_sink;
pub mod selector;
pub mod serialize;

pub use tree::{
    AttachShadowError, Attribute, DomTree, Node, NodeData, NodeId, ShadowRoot,
    ShadowRootMode,
};
pub use tree_sink::{parse_fragment, parse_fragment_with_context, parse_html, parse_srcdoc};

#[cfg(test)]
mod send_check {
    fn assert_send<T: Send>() {}

    /// Navigation parses a document on a blocking thread and hands the tree
    /// to the page's own thread.
    #[test]
    fn dom_tree_is_send() {
        assert_send::<crate::DomTree>();
    }
}
