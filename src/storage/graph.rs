use std::collections::{HashMap, HashSet};
use uuid::Uuid;

pub enum Value {
    String(String),
    Int(i64),
    Float(f64),
    Boolean(bool),
    Array(Vec<Value>),
}

pub struct Node {
    id: Uuid,
    label: String,
    propeties: HashMap<String, Value>,
    out_edges: Vec<Uuid>,
    in_edges: Vec<Uuid>,
}

pub struct Edge {
    id: Uuid,
    label: String,
    from: Uuid,
    to: Uuid,
    properties: HashMap<String, Value>,
}

pub struct Graph {
    node_store: HashMap<Uuid, Node>,
    edge_store: HashMap<Uuid, Edge>,
    label_index: HashMap<String, HashSet<Uuid>>,
}

impl Graph {
    #[must_use]
    pub fn new() -> Self {
        Self {
            node_store: HashMap::new(),
            edge_store: HashMap::new(),
            label_index: HashMap::new(),
        }
    }

    pub fn add_node(&mut self, node: Node) {
        self.label_index
            .entry(node.label.clone())
            .or_default()
            .insert(node.id);
        self.node_store.insert(node.id, node);
    }

    pub fn add_edge(&mut self, edge: Edge) {
        self.node_store
            .get_mut(&edge.from)
            .expect("Add error handling here")
            .out_edges
            .push(edge.id);
        self.node_store
            .get_mut(&edge.to)
            .expect("Add error handling here")
            .in_edges
            .push(edge.id);

        self.edge_store.insert(edge.id, edge);
    }

    pub fn delete_node(&mut self, id: Uuid) {
        let (incoming, outgoing) = {
            let node = self.node_store.get(&id).expect("non-existent node");
            (node.in_edges.clone(), node.out_edges.clone())
        };

        for edge_id in incoming {
            let edge = self.edge_store.remove(&edge_id).unwrap();

            self.node_store
                .get_mut(&edge.from)
                .unwrap()
                .out_edges
                .retain(|edge| *edge != edge_id);
        }

        for edge_id in outgoing {
            let edge = self.edge_store.remove(&edge_id).unwrap();

            self.node_store
                .get_mut(&edge.to)
                .unwrap()
                .in_edges
                .retain(|edge| *edge != edge_id);
        }

        self.node_store.remove(&id);
    }
}
