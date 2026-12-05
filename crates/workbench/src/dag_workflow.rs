//! Clean-room AG9 Typed DAG Workflow Engine & Unified MultiQC Exporter (`R09 OwnGenome` clean-room).
//! Pure Rust topological scheduler with deterministic SHA-256 checkpoints and zero Docker dependency.

use crate::{Error, formats};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DagNodeSpec {
    pub id: String,
    pub kind: String,
    pub depends_on: Vec<String>,
    pub params: BTreeMap<String, String>,
    #[serde(default)]
    pub simulate_cancel: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DagSpec {
    pub dag_run_id: String,
    pub title: String,
    pub nodes: Vec<DagNodeSpec>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DagValidationReport {
    pub valid: bool,
    pub node_count: usize,
    pub topological_order: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DagNodeExecution {
    pub node_id: String,
    pub kind: String,
    pub status: String,
    pub reused_from_checkpoint: bool,
    pub input_digest: String,
    pub output_digest: String,
    pub output_json: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DagExecutionResult {
    pub dag_run_id: String,
    pub title: String,
    pub topological_order: Vec<String>,
    pub completed_count: usize,
    pub reused_count: usize,
    pub cancelled_count: usize,
    pub executions: Vec<DagNodeExecution>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MultiQcCheckpointRow {
    pub dag_run_id: String,
    pub node_id: String,
    pub status: String,
    pub input_digest: String,
    pub output_digest: String,
    pub output_json: String,
}

pub fn validate_dag(spec: &DagSpec) -> Result<DagValidationReport, Error> {
    if spec.dag_run_id.trim().is_empty() || spec.nodes.is_empty() {
        return Err(Error::Invalid(
            "DAG specification requires non-empty `dag_run_id` and at least 1 node.",
        ));
    }
    let mut seen = HashSet::new();
    let mut in_deg: HashMap<String, usize> = HashMap::new();
    let mut children: HashMap<String, Vec<String>> = HashMap::new();

    for n in &spec.nodes {
        let id = n.id.trim();
        if id.is_empty() {
            return Err(Error::Invalid("DAG node id must not be empty."));
        }
        if !seen.insert(id.to_owned()) {
            return Err(Error::Invalid("Duplicate node id in DAG specification."));
        }
        in_deg.insert(id.to_owned(), 0);
        children.insert(id.to_owned(), Vec::new());
    }

    for n in &spec.nodes {
        for dep in &n.depends_on {
            if !seen.contains(dep.as_str()) {
                return Err(Error::Invalid(
                    "DAG dependency references an unknown node id.",
                ));
            }
            if dep == &n.id {
                return Err(Error::Invalid(
                    "E_DAG_CYCLE: Self-dependency detected in workflow DAG.",
                ));
            }
            children.entry(dep.clone()).or_default().push(n.id.clone());
            *in_deg.entry(n.id.clone()).or_insert(0) += 1;
        }
    }

    let mut q: VecDeque<String> = spec
        .nodes
        .iter()
        .filter(|n| in_deg.get(&n.id).copied().unwrap_or(0) == 0)
        .map(|n| n.id.clone())
        .collect();
    let mut order = Vec::with_capacity(spec.nodes.len());

    while let Some(u) = q.pop_front() {
        order.push(u.clone());
        if let Some(ch) = children.get(&u) {
            for v in ch {
                let d = in_deg.get_mut(v).expect("node exists");
                *d -= 1;
                if *d == 0 {
                    q.push_back(v.clone());
                }
            }
        }
    }

    if order.len() != spec.nodes.len() {
        return Err(Error::Invalid(
            "E_DAG_CYCLE: Cycle detected in workflow DAG specification.",
        ));
    }

    Ok(DagValidationReport {
        valid: true,
        node_count: spec.nodes.len(),
        topological_order: order,
    })
}

pub fn execute_dag_with_checkpoints(
    spec: &DagSpec,
    existing_completed: &HashMap<(String, String), (String, String)>,
) -> Result<DagExecutionResult, Error> {
    let val = validate_dag(spec)?;
    let node_map: HashMap<&str, &DagNodeSpec> =
        spec.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut status_by_id: HashMap<String, String> = HashMap::new();
    let mut output_digest_by_id: HashMap<String, String> = HashMap::new();

    let mut executions = Vec::with_capacity(val.topological_order.len());
    let mut completed_count = 0usize;
    let mut reused_count = 0usize;
    let mut cancelled_count = 0usize;

    for nid in &val.topological_order {
        let node = node_map[nid.as_str()];
        let parent_cancelled = node.depends_on.iter().any(|d| {
            status_by_id
                .get(d)
                .map(|s| s != "completed")
                .unwrap_or(true)
        });

        let mut parent_digests: Vec<String> = node
            .depends_on
            .iter()
            .map(|d| {
                format!(
                    "{}:{}",
                    d,
                    output_digest_by_id.get(d).cloned().unwrap_or_default()
                )
            })
            .collect();
        parent_digests.sort();

        let param_str = serde_json::to_string(&node.params)?;
        let input_material = format!(
            "{}|{}|{}|{:?}",
            node.id, node.kind, param_str, parent_digests
        );
        let input_digest = formats::sha256_str(&input_material);

        if node.simulate_cancel || parent_cancelled {
            cancelled_count += 1;
            status_by_id.insert(node.id.clone(), "cancelled".to_owned());
            output_digest_by_id.insert(node.id.clone(), String::new());
            executions.push(DagNodeExecution {
                node_id: node.id.clone(),
                kind: node.kind.clone(),
                status: "cancelled".to_owned(),
                reused_from_checkpoint: false,
                input_digest,
                output_digest: String::new(),
                output_json: String::new(),
            });
            continue;
        }

        if let Some((saved_json, saved_digest)) =
            existing_completed.get(&(node.id.clone(), input_digest.clone()))
        {
            completed_count += 1;
            reused_count += 1;
            status_by_id.insert(node.id.clone(), "completed".to_owned());
            output_digest_by_id.insert(node.id.clone(), saved_digest.clone());
            executions.push(DagNodeExecution {
                node_id: node.id.clone(),
                kind: node.kind.clone(),
                status: "completed".to_owned(),
                reused_from_checkpoint: true,
                input_digest,
                output_digest: saved_digest.clone(),
                output_json: saved_json.clone(),
            });
            continue;
        }

        let output_json = serde_json::to_string(&serde_json::json!({
            "node_id": node.id,
            "kind": node.kind,
            "input_digest": input_digest,
            "params": node.params,
        }))?;
        let output_digest = formats::sha256_str(&output_json);
        completed_count += 1;
        status_by_id.insert(node.id.clone(), "completed".to_owned());
        output_digest_by_id.insert(node.id.clone(), output_digest.clone());
        executions.push(DagNodeExecution {
            node_id: node.id.clone(),
            kind: node.kind.clone(),
            status: "completed".to_owned(),
            reused_from_checkpoint: false,
            input_digest,
            output_digest,
            output_json,
        });
    }

    Ok(DagExecutionResult {
        dag_run_id: spec.dag_run_id.clone(),
        title: spec.title.clone(),
        topological_order: val.topological_order,
        completed_count,
        reused_count,
        cancelled_count,
        executions,
    })
}

pub fn build_multiqc_report(
    project_name: &str,
    rows: &[MultiQcCheckpointRow],
    format: &str,
) -> Result<String, Error> {
    let fmt = format.trim().to_ascii_lowercase();
    match fmt.as_str() {
        "json" => Ok(serde_json::to_string_pretty(&serde_json::json!({
            "project": project_name,
            "engine": "GenomePlus MultiQC Clean-Room Synthesizer",
            "node_count": rows.len(),
            "nodes": rows,
        }))?),
        "csv" => {
            let mut out = String::from("dag_run_id,node_id,status,input_digest,output_digest\n");
            for r in rows {
                out.push_str(&format!(
                    "{},{},{},{},{}\n",
                    r.dag_run_id, r.node_id, r.status, r.input_digest, r.output_digest
                ));
            }
            Ok(out)
        }
        "html" => {
            let mut body = String::new();
            for r in rows {
                body.push_str(&format!(
                    "<tr><td>{}</td><td>{}</td><td>{}</td><td><code>{}</code></td><td><code>{}</code></td></tr>\n",
                    r.dag_run_id, r.node_id, r.status, r.input_digest, r.output_digest
                ));
            }
            Ok(format!(
                "<!doctype html><html><head><meta charset=\"utf-8\"><title>GenomePlus MultiQC · {project_name}</title></head><body><h1>GenomePlus Unified MultiQC Report · {project_name}</h1><p>Checkpoints: {}</p><table><thead><tr><th>Run</th><th>Node</th><th>Status</th><th>Input SHA-256</th><th>Output SHA-256</th></tr></thead><tbody>\n{body}</tbody></table></body></html>",
                rows.len()
            ))
        }
        _ => Err(Error::Invalid(
            "MultiQC report format must be `html`, `json`, or `csv`.",
        )),
    }
}
