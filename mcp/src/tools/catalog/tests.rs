//! Purpose: Verify complete metadata coverage, annotation attachment, and tool filtering.

use super::*;
use crate::FfmServer;

#[test]
fn every_registered_tool_has_metadata_and_no_extra_entries_exist() {
    for &name in TOOL_NAMES {
        assert!(
            metadata(name).is_some(),
            "missing catalog metadata for `{name}`"
        );
    }
    assert_eq!(table::TABLE.len(), TOOL_NAMES.len());
}

#[test]
fn router_attaches_annotations_to_registered_tools() {
    let tools = FfmServer::tool_router().list_all();
    assert_eq!(tools.len(), TOOL_NAMES.len());
    for tool in &tools {
        assert!(
            tool.annotations.is_some(),
            "missing annotations: {}",
            tool.name
        );
    }

    let kbdx = tools.iter().find(|t| t.name == "kbdx").unwrap();
    let kbdx_ann = kbdx.annotations.as_ref().unwrap();
    assert_eq!(kbdx_ann.title.as_deref(), Some("Export KeePass database"));
    assert_eq!(kbdx_ann.read_only_hint, Some(false));
    assert_eq!(kbdx_ann.destructive_hint, Some(false));

    let list_dir = tools.iter().find(|t| t.name == "list_directory").unwrap();
    assert_eq!(
        list_dir.annotations.as_ref().unwrap().read_only_hint,
        Some(true)
    );
}

#[test]
fn catalog_reports_typed_dispatch_and_audit_metadata() {
    let tools = FfmServer::tool_router().list_all();
    let session = tools
        .iter()
        .find(|t| t.name == "ffm_session_start")
        .unwrap();
    let sess_ann = session.annotations.as_ref().unwrap();
    assert_eq!(sess_ann.destructive_hint, Some(true));
    assert_eq!(sess_ann.open_world_hint, Some(true));

    assert_eq!(dispatch_kind("list_directory"), DispatchKind::BlockingSync);
    assert_eq!(dispatch_kind("s3_list_buckets"), DispatchKind::Async);
    assert_eq!(dispatch_kind("ffm_session_start"), DispatchKind::Async);
    assert_eq!(audit_visibility("delete"), AuditVisibility::Sensitive);
    assert_eq!(audit_visibility("kbdx"), AuditVisibility::Sensitive);
    assert_eq!(audit_visibility("view_file"), AuditVisibility::Standard);
}

#[test]
fn tool_filter_subsets_groups_and_disables_individual_tools() {
    let filter = ToolFilter::from_names(
        &["core".to_owned(), "S3".to_owned(), "core".to_owned()],
        &["s3_delete".to_owned(), " s3_delete ".to_owned()],
    )
    .unwrap();
    assert!(matches!(filter.groups, GroupScope::Only(_)));
    let mut router = FfmServer::tool_router();
    filter.apply(&mut router);

    let names: Vec<String> = router
        .list_all()
        .into_iter()
        .map(|t| t.name.into_owned())
        .collect();
    assert!(names.contains(&"list_directory".to_owned()));
    assert!(names.contains(&"s3_list_buckets".to_owned()));
    assert!(!names.contains(&"s3_delete".to_owned()));
    assert!(!names.contains(&"write_file".to_owned()));
    assert_eq!(names.len(), 20);
}

#[test]
fn tool_group_and_tool_name_parse_and_reject_unknown_values() {
    for group in [
        ToolGroup::Core,
        ToolGroup::Write,
        ToolGroup::Search,
        ToolGroup::Batch,
        ToolGroup::Bookmarks,
        ToolGroup::Symlinks,
        ToolGroup::Analysis,
        ToolGroup::S3,
        ToolGroup::Keepass,
        ToolGroup::System,
        ToolGroup::Session,
    ] {
        assert_eq!(ToolGroup::parse(group.as_str()), Ok(group));
    }
    let parsed = ToolName::parse("view_file").unwrap();
    assert_eq!(parsed.as_str(), "view_file");
    assert_eq!(parsed.to_string(), "view_file");
    assert!(ToolFilter::from_names(&["unknown_group".to_owned()], &[]).is_err());
    assert!(ToolFilter::from_names(&[], &["nonexistent_tool".to_owned()]).is_err());
}

#[test]
fn filter_with_all_groups_and_empty_router_annotations_handle_edge_cases() {
    let filter = ToolFilter::from_names(&[], &["s3_delete".to_owned()]).unwrap();
    assert!(filter.allows("view_file"));
    assert!(!filter.allows("s3_delete"));

    let mut empty = ToolRouter::<FfmServer>::new();
    apply_annotations(&mut empty);
    assert_eq!(empty.list_all().len(), 0);
}

#[test]
fn catalog_table_builders_classify_audit_and_boundary_policies() {
    let add = ToolEffect::Mutating {
        impact: MutationImpact::Additive,
        idempotency: Idempotency::NonIdempotent,
    };
    let destr = ToolEffect::Mutating {
        impact: MutationImpact::Destructive,
        idempotency: Idempotency::Idempotent,
    };
    assert_eq!(
        table::ro_sync(ToolGroup::Core).boundary,
        ToolBoundary::LocalConfined
    );
    assert_eq!(
        table::rw_sync(ToolGroup::Write, add).audit,
        AuditVisibility::Standard
    );
    assert_eq!(
        table::rw_sync(ToolGroup::Write, destr).audit,
        AuditVisibility::Sensitive
    );
    assert_eq!(
        table::s3_async(ToolEffect::ReadOnly).audit,
        AuditVisibility::Standard
    );
    assert_eq!(table::s3_async(add).audit, AuditVisibility::Sensitive);
    assert_eq!(
        table::session_async(ToolEffect::ReadOnly).boundary,
        ToolBoundary::OpenWorld
    );
}
