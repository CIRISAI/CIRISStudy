//! A trial, kept in no repository: whether a crate outside CIRISServer can implement its `Adapter` and reach
//! CIRISPersist, the Kernel and the node's key through it. It is compiled and never run.
use ciris_server::ciris_persist::ask::audience::{may_receive, placement_of};
use ciris_server::ciris_persist::ask::produce::{file_row, ContentFacts, FileAddress, FileBody, GroupKind, Pen, RoomVoice};
use ciris_server::ciris_persist::ask::rows::{load_row, rows_by_family, Loaded};
use ciris_server::ciris_persist::federation::edition2::emit::{draft_row, sorted_map};
use ciris_server::ciris_persist::federation::edition2::names::RowId;
use ciris_server::ciris_persist::federation::edition2::produce::{composite_public_key, signer_identity};
use ciris_server::ciris_persist::present::k5;
use ciris_server::{Adapter, AdapterConfig, AdapterContext, AdapterStatus};

pub struct Study;

/// The node's pen, as CIRISServer's own `scorer::node_pen` takes it.
pub async fn node_pen(ctx: &AdapterContext) -> anyhow::Result<Pen> {
    let signer = ctx.engine.composite_signer("ciris_study_node").map_err(|e| anyhow::anyhow!("{e}"))?;
    let (kid, iss) = signer_identity(signer).await.map_err(|e| anyhow::anyhow!("{e}"))?;
    let _key = composite_public_key(signer).await.map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(Pen { kid, iss })
}

pub async fn one_row(ctx: &AdapterContext, family: &str, payload: &ciris_verify_core::cde::Value) -> anyhow::Result<RowId> {
    let pen = node_pen(ctx).await?;
    let draft = draft_row(&pen.kid, &pen.iss, &pen.iss, "scores", family, payload).map_err(|e| anyhow::anyhow!("{e:?}"))?;
    let statement = ctx.engine.sign_draft(&draft).await.map_err(|e| anyhow::anyhow!("{e}"))?;
    ctx.engine.put_edition2_statement(&statement, None).await.map_err(|e| anyhow::anyhow!("{e}"))?;
    let _state = ctx.engine.submit_voice(&statement).await.map_err(|e| anyhow::anyhow!("{e}"))?;
    RowId::of_statement(&statement).ok_or_else(|| anyhow::anyhow!("no row id"))
}

pub async fn reads(ctx: &AdapterContext, id: &RowId, peer: &String) -> anyhow::Result<usize> {
    let dir = ctx.engine.federation_directory();
    let ids = rows_by_family(dir.as_ref(), "study:statement").await.map_err(|e| anyhow::anyhow!("{e}"))?;
    if let Loaded::Row(row) = load_row(dir.as_ref(), id).await.map_err(|e| anyhow::anyhow!("{e}"))? {
        let _ = (&row.signer, &row.refs, &row.payload);
    }
    let _ = placement_of(dir.as_ref(), id).await;
    let _ = may_receive(dir.as_ref(), id, peer).await;
    let _ = ctx.engine.file_bytes(&[0u8; 32]).await;
    let _ = sorted_map(vec![]);
    let _: Option<k5::study::Act> = None;
    let _ = |pen: &Pen, group: &str, head: &[u8; 32]| {
        file_row(
            pen,
            FileAddress::Digest("sha256:00"),
            0,
            None,
            &FileBody::Public { format: "application/json", name: "x.json", codec: None },
            &ContentFacts { kind: GroupKind::Community, group, head, prev: None, further_prev: &[], answers: None, voice: RoomVoice::Public, asserted_at_ms: 0 },
        )
    };
    Ok(ids.len())
}

#[async_trait::async_trait]
impl Adapter for Study {
    fn adapter_config(&self) -> AdapterConfig {
        unimplemented!()
    }
    fn status(&self) -> AdapterStatus {
        unimplemented!()
    }
    fn routers(&self, _ctx: &AdapterContext) -> Vec<axum::Router> {
        vec![axum::Router::new().route("/study/v1/health", axum::routing::get(|| async { "ok" }))]
    }
    async fn start(&self, ctx: &AdapterContext) -> anyhow::Result<()> {
        let _ = (&ctx.key_id, &ctx.cfg);
        Ok(())
    }
    async fn run_lifecycle(&self, _ctx: &AdapterContext, mut shutdown: tokio::sync::watch::Receiver<bool>) -> anyhow::Result<()> {
        let _ = shutdown.changed().await;
        Ok(())
    }
}
