//! A clip a device brought from the library on its PC: its edits made again from its original,
//! its poster's frame, its star and its collections.
use crate::enqueue::{carried_version, queue_cut, request_cut, set_poster, CutTarget};
use crate::Ctx;
use reel_core::Carry;
use reel_store::models::{Clip, Collection, Rendition};

/// The edits as versions queued in the order the library had them: the current one apart, for
/// the ingest to make before the clip is published, the rest for after.
pub struct Versions {
    pub current: Option<Rendition>,
    pub rest: Vec<Rendition>,
}

pub async fn versions(
    ctx: &Ctx,
    clip_id: &str,
    master_id: &str,
    carry: &Carry,
) -> anyhow::Result<Versions> {
    let have = ctx.store.renditions_of(clip_id).await?;
    let mut out = Versions {
        current: None,
        rest: Vec::new(),
    };
    for c in &carry.cuts {
        // an ingest that runs again finds the versions its first run queued
        let r = match have
            .iter()
            .find(|r| r.carried_from.as_deref() == Some(c.key.as_str()))
        {
            Some(r) => r.clone(),
            None => {
                let recipe = serde_json::to_string(&c.recipe)?;
                carried_version(ctx, clip_id, master_id, &c.key, &recipe).await?
            }
        };
        if carry.current.as_deref() == Some(c.key.as_str()) {
            out.current = Some(r);
        } else {
            out.rest.push(r);
        }
    }
    Ok(out)
}

/// Once the clip is published: the other edits' jobs, the poster's frame, the star and the
/// collections.
pub async fn after_publish(
    ctx: &Ctx,
    clip_id: &str,
    carry: &Carry,
    rest: &[Rendition],
) -> anyhow::Result<()> {
    for r in rest.iter().filter(|r| r.state == "queued") {
        queue_cut(ctx, r, true).await?;
    }
    let Some(clip) = ctx.store.clip(clip_id).await? else {
        return Ok(());
    };
    if let Some(at) = carry.poster_time {
        if let Err(e) = set_poster(ctx, &clip, at).await {
            tracing::warn!(clip = %clip.id, error = %e, "the poster's frame it brought was not set");
        }
    }
    marks(ctx, &clip, carry).await
}

/// The star and the collections, for the clip's owner; each is there once however often.
pub async fn marks(ctx: &Ctx, clip: &Clip, carry: &Carry) -> anyhow::Result<()> {
    let Some(owner) = clip.owner_id.as_deref() else {
        return Ok(());
    };
    if carry.starred {
        ctx.store.star(owner, &clip.id).await?;
    }
    for name in &carry.collections {
        let set = match ctx.store.own_collection_named(owner, name).await? {
            Some(c) => c,
            None => {
                let c = Collection::new(name, Some(owner.to_string()));
                ctx.store.insert_collection(&c).await?;
                c
            }
        };
        ctx.store.add_to_collection(&set.id, &clip.id).await?;
    }
    Ok(())
}

/// A clip the server has already, sent again with what it brings: the edits it lacks are made
/// (one that failed, again), the current one becoming current once made; the star and the
/// collections are added, and the description where it has none. Its title, its poster and its
/// own versions stay. How many edits were queued.
pub async fn merge(ctx: &Ctx, clip: &Clip, carry: &Carry) -> anyhow::Result<usize> {
    if clip.state != "ready" || clip.deleted_at.is_some() {
        return Ok(0);
    }
    if clip.description.trim().is_empty() && !carry.description.is_empty() {
        ctx.store
            .update_clip_text(&clip.id, None, Some(&carry.description))
            .await?;
    }
    marks(ctx, clip, carry).await?;
    let have = ctx.store.renditions_of(&clip.id).await?;
    let mut queued = 0;
    for c in &carry.cuts {
        let same: Vec<&Rendition> = have
            .iter()
            .filter(|r| r.carried_from.as_deref() == Some(c.key.as_str()))
            .collect();
        if same.iter().any(|r| r.state != "failed") {
            continue;
        }
        for r in same {
            ctx.store.delete_rendition(&r.id).await?;
        }
        let target = CutTarget::Carried {
            key: c.key.clone(),
            current: carry.current.as_deref() == Some(c.key.as_str()),
        };
        request_cut(ctx, clip, c.recipe.clone(), target).await?;
        queued += 1;
    }
    if queued > 0 {
        tracing::info!(clip = %clip.id, queued, "edits a device brought along, made again");
    }
    Ok(queued)
}
