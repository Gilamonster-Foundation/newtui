//! Display order and evaluation order differ when a later field drives an earlier one.
use super::{Catalogs, CompoundSpec, FieldKind, FieldSpec, Selections, SpecError};
use std::collections::{BTreeMap, VecDeque};

#[derive(Debug)]
pub(super) struct Node {
    pub field: FieldSpec,
    pub parent: Option<usize>,
}

#[derive(Debug)]
pub(super) struct Plan {
    pub root: String,
    pub label: String,
    pub nodes: Vec<Node>,
    pub index: BTreeMap<String, usize>,
    pub order: Vec<usize>,
}

impl Plan {
    pub fn compile(
        spec: CompoundSpec,
        catalogs: &Catalogs,
        initial: &Selections,
    ) -> Result<Self, SpecError> {
        let mut plan = Self {
            root: spec.id,
            label: spec.label,
            nodes: vec![],
            index: BTreeMap::new(),
            order: vec![],
        };
        let mut stack: Vec<_> = spec.fields.into_iter().rev().map(|f| (None, f)).collect();
        while let Some((parent, mut field)) = stack.pop() {
            let i = plan.nodes.len();
            let id = field.id();
            if id == plan.root || plan.index.insert(id.to_owned(), i).is_some() {
                return Err(SpecError::new(id, "duplicate field ID"));
            }
            if let FieldKind::Group(g) = &mut field.kind {
                stack.extend(g.fields.drain(..).rev().map(|child| (Some(i), child)));
            }
            plan.nodes.push(Node { field, parent });
        }
        for id in initial.keys() {
            plan.leaf(id, id)?;
        }
        plan.order = plan.dependencies(catalogs)?;
        Ok(plan)
    }

    fn leaf(&self, owner: &str, id: &str) -> Result<usize, SpecError> {
        self.index
            .get(id)
            .copied()
            .filter(|&i| self.nodes[i].field.source().is_some())
            .ok_or_else(|| SpecError::new(owner, format!("unknown leaf {id:?}")))
    }

    // A case can refer to a choice in any catalog the driver can resolve.
    // An empty catalog may still be waiting for its first refresh.
    fn check_choice(
        &self,
        owner: &str,
        driver: usize,
        choice: &str,
        catalogs: &Catalogs,
    ) -> Result<(), SpecError> {
        let field = &self.nodes[driver].field;
        let possible = |name: &str| {
            catalogs.get(name).is_none_or(|c| {
                c.choices().is_empty() || c.choices().iter().any(|v| v.id == choice)
            })
        };
        let known = match &field.source_by {
            Some(by) => by.cases.values().any(|name| possible(name)),
            None => field.source().is_some_and(possible),
        };
        if !known {
            return Err(SpecError::new(
                owner,
                format!("unknown choice {choice:?} for {:?}", field.id()),
            ));
        }
        Ok(())
    }

    fn dependencies(&self, catalogs: &Catalogs) -> Result<Vec<usize>, SpecError> {
        let mut incoming = vec![0usize; self.nodes.len()];
        let mut outgoing = vec![vec![]; self.nodes.len()];
        for (i, node) in self.nodes.iter().enumerate() {
            let f = &node.field;
            let check = |name: &str| {
                if catalogs.contains_key(name) {
                    Ok(())
                } else {
                    Err(SpecError::new(f.id(), format!("unknown catalog {name:?}")))
                }
            };
            let mut depends = |j: usize| {
                incoming[i] += 1;
                outgoing[j].push(i);
            };
            if let Some(parent) = node.parent {
                depends(parent);
            }
            for c in f.conditions() {
                let driver = self.leaf(f.id(), &c.field)?;
                self.check_choice(f.id(), driver, &c.equals, catalogs)?;
                depends(driver);
            }
            if let Some(by) = &f.source_by {
                if f.source().is_none() {
                    return Err(SpecError::new(f.id(), "a group cannot select a catalog"));
                }
                let driver = self.leaf(f.id(), &by.field)?;
                depends(driver);
                for (choice, source) in &by.cases {
                    self.check_choice(f.id(), driver, choice, catalogs)?;
                    check(source)?;
                }
            } else if let Some(source) = f.source() {
                check(source)?;
            }
        }
        let mut ready: VecDeque<_> = (0..incoming.len()).filter(|&i| incoming[i] == 0).collect();
        let mut order = Vec::new();
        while let Some(i) = ready.pop_front() {
            order.push(i);
            for &j in &outgoing[i] {
                incoming[j] -= 1;
                if incoming[j] == 0 {
                    ready.push_back(j);
                }
            }
        }
        if let Some(i) = incoming.iter().position(|&n| n > 0) {
            return Err(SpecError::new(self.nodes[i].field.id(), "dependency cycle"));
        }
        Ok(order)
    }
}
