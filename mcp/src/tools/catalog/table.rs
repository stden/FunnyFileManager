//! Purpose: Static metadata table covering every tool in `TOOL_NAMES`.

use super::{
    AuditVisibility, DispatchKind, Idempotency, MutationImpact, ToolBoundary, ToolEffect,
    ToolGroup, ToolMeta,
};

const MUT_ADD_NONIDEM: ToolEffect = ToolEffect::Mutating {
    impact: MutationImpact::Additive,
    idempotency: Idempotency::NonIdempotent,
};
const MUT_ADD_IDEM: ToolEffect = ToolEffect::Mutating {
    impact: MutationImpact::Additive,
    idempotency: Idempotency::Idempotent,
};
const MUT_DESTR_NONIDEM: ToolEffect = ToolEffect::Mutating {
    impact: MutationImpact::Destructive,
    idempotency: Idempotency::NonIdempotent,
};
const MUT_DESTR_IDEM: ToolEffect = ToolEffect::Mutating {
    impact: MutationImpact::Destructive,
    idempotency: Idempotency::Idempotent,
};

pub(super) const fn ro_sync(group: ToolGroup) -> ToolMeta {
    ToolMeta {
        group,
        effect: ToolEffect::ReadOnly,
        boundary: ToolBoundary::LocalConfined,
        dispatch: DispatchKind::BlockingSync,
        audit: AuditVisibility::Standard,
    }
}

pub(super) const fn rw_sync(group: ToolGroup, effect: ToolEffect) -> ToolMeta {
    let audit = if effect.is_destructive() {
        AuditVisibility::Sensitive
    } else {
        AuditVisibility::Standard
    };
    ToolMeta {
        group,
        effect,
        boundary: ToolBoundary::LocalConfined,
        dispatch: DispatchKind::BlockingSync,
        audit,
    }
}

pub(super) const fn s3_async(effect: ToolEffect) -> ToolMeta {
    let audit = if effect.is_read_only() {
        AuditVisibility::Standard
    } else {
        AuditVisibility::Sensitive
    };
    ToolMeta {
        group: ToolGroup::S3,
        effect,
        boundary: ToolBoundary::OpenWorld,
        dispatch: DispatchKind::Async,
        audit,
    }
}

pub(super) const fn session_async(effect: ToolEffect) -> ToolMeta {
    ToolMeta {
        group: ToolGroup::Session,
        effect,
        boundary: ToolBoundary::OpenWorld,
        dispatch: DispatchKind::Async,
        audit: AuditVisibility::Sensitive,
    }
}

pub(super) const TABLE: &[(&str, ToolMeta)] = &[
    // Core
    ("list_directory", ro_sync(ToolGroup::Core)),
    ("sort_directory", ro_sync(ToolGroup::Core)),
    ("get_file_info", ro_sync(ToolGroup::Core)),
    ("view_file", ro_sync(ToolGroup::Core)),
    ("head_file", ro_sync(ToolGroup::Core)),
    ("tail_file", ro_sync(ToolGroup::Core)),
    ("read_lines", ro_sync(ToolGroup::Core)),
    ("text_format", ro_sync(ToolGroup::Core)),
    ("file_stats", ro_sync(ToolGroup::Core)),
    ("compare_files", ro_sync(ToolGroup::Core)),
    ("file_checksum", ro_sync(ToolGroup::Core)),
    ("format_size_tool", ro_sync(ToolGroup::Core)),
    ("unique_name", ro_sync(ToolGroup::Core)),
    ("disk_usage", ro_sync(ToolGroup::Core)),
    // Write
    ("create_file", rw_sync(ToolGroup::Write, MUT_ADD_NONIDEM)),
    ("write_file", rw_sync(ToolGroup::Write, MUT_DESTR_IDEM)),
    ("append_file", rw_sync(ToolGroup::Write, MUT_ADD_NONIDEM)),
    ("create_directory", rw_sync(ToolGroup::Write, MUT_ADD_IDEM)),
    ("copy", rw_sync(ToolGroup::Write, MUT_ADD_NONIDEM)),
    ("move_rename", rw_sync(ToolGroup::Write, MUT_DESTR_NONIDEM)),
    ("delete", rw_sync(ToolGroup::Write, MUT_DESTR_IDEM)),
    ("replace", rw_sync(ToolGroup::Write, MUT_DESTR_IDEM)),
    (
        "delete_by_pattern",
        rw_sync(ToolGroup::Write, MUT_DESTR_IDEM),
    ),
    ("permissions", rw_sync(ToolGroup::Write, MUT_DESTR_IDEM)),
    // Search
    ("search", ro_sync(ToolGroup::Search)),
    ("grep", ro_sync(ToolGroup::Search)),
    ("tree", ro_sync(ToolGroup::Search)),
    ("glob", ro_sync(ToolGroup::Search)),
    ("find", ro_sync(ToolGroup::Search)),
    // Batch
    ("batch_copy", rw_sync(ToolGroup::Batch, MUT_ADD_NONIDEM)),
    ("batch_move", rw_sync(ToolGroup::Batch, MUT_DESTR_NONIDEM)),
    ("batch_delete", rw_sync(ToolGroup::Batch, MUT_DESTR_IDEM)),
    // Bookmarks
    ("set_bookmark", rw_sync(ToolGroup::Bookmarks, MUT_ADD_IDEM)),
    ("get_bookmark", ro_sync(ToolGroup::Bookmarks)),
    ("list_bookmarks", ro_sync(ToolGroup::Bookmarks)),
    (
        "delete_bookmark",
        rw_sync(ToolGroup::Bookmarks, MUT_DESTR_IDEM),
    ),
    // Symlinks
    (
        "create_symlink",
        rw_sync(ToolGroup::Symlinks, MUT_ADD_NONIDEM),
    ),
    ("read_symlink", ro_sync(ToolGroup::Symlinks)),
    // Analysis
    ("analyse_directory", ro_sync(ToolGroup::Analysis)),
    ("find_duplicates", ro_sync(ToolGroup::Analysis)),
    ("compare_directories", ro_sync(ToolGroup::Analysis)),
    ("recent_files", ro_sync(ToolGroup::Analysis)),
    ("largest_files", ro_sync(ToolGroup::Analysis)),
    // S3
    ("s3_list_profiles", ro_sync(ToolGroup::S3)),
    ("s3_list_buckets", s3_async(ToolEffect::ReadOnly)),
    ("s3_list_objects", s3_async(ToolEffect::ReadOnly)),
    ("s3_download", s3_async(MUT_DESTR_IDEM)),
    ("s3_upload", s3_async(MUT_DESTR_IDEM)),
    ("s3_delete", s3_async(MUT_DESTR_IDEM)),
    ("s3_copy", s3_async(MUT_DESTR_IDEM)),
    // KeePass
    (
        "kbdx",
        ToolMeta {
            group: ToolGroup::Keepass,
            effect: MUT_ADD_IDEM,
            boundary: ToolBoundary::LocalConfined,
            dispatch: DispatchKind::BlockingSync,
            audit: AuditVisibility::Sensitive,
        },
    ),
    // System
    ("list_drives", ro_sync(ToolGroup::System)),
    ("system_info", ro_sync(ToolGroup::System)),
    ("which", ro_sync(ToolGroup::System)),
    // Session
    ("ffm_session_start", session_async(MUT_DESTR_NONIDEM)),
    ("ffm_session_catalog", session_async(ToolEffect::ReadOnly)),
    ("ffm_session_state", session_async(ToolEffect::ReadOnly)),
    ("ffm_session_action", session_async(MUT_DESTR_NONIDEM)),
    ("ffm_session_input", session_async(MUT_DESTR_NONIDEM)),
    ("ffm_session_wait", session_async(ToolEffect::ReadOnly)),
    ("ffm_session_resize", session_async(MUT_ADD_IDEM)),
    ("ffm_session_cancel", session_async(MUT_ADD_IDEM)),
    ("ffm_session_close", session_async(MUT_DESTR_NONIDEM)),
];
