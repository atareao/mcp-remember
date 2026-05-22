use mcp_rememberme::db::{operations, schema};

async fn setup() -> sqlx::SqlitePool {
    let pool = sqlx::SqlitePool::connect(":memory:").await.unwrap();
    schema::init_db(&pool).await.unwrap();
    pool
}

#[tokio::test]
async fn test_add_remember() {
    let pool = setup().await;

    let remember = operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "I left the car at home".to_string(),
            tags: vec!["home".to_string()],
        },
    )
    .await
    .unwrap();

    assert_eq!(remember.text, "I left the car at home");
    assert_eq!(remember.tags, vec!["home"]);
    assert!(!remember.id.to_string().is_empty());
    assert!(remember.deleted_at.is_none());
}

#[tokio::test]
async fn test_add_remember_empty_text() {
    let pool = setup().await;

    assert!(
        operations::add_remember(
            &pool,
            operations::AddRememberParams {
                text: "".to_string(),
                tags: vec![],
            },
        )
        .await
        .is_err()
    );

    assert!(
        operations::add_remember(
            &pool,
            operations::AddRememberParams {
                text: "   ".to_string(),
                tags: vec![],
            },
        )
        .await
        .is_err()
    );
}

#[tokio::test]
async fn test_add_remember_with_tags() {
    let pool = setup().await;

    let remember = operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "Meeting notes".to_string(),
            tags: vec!["work".to_string(), "important".to_string()],
        },
    )
    .await
    .unwrap();

    assert_eq!(remember.tags.len(), 2);
    assert!(remember.tags.contains(&"work".to_string()));
    assert!(remember.tags.contains(&"important".to_string()));
}

#[tokio::test]
async fn test_list_remembers() {
    let pool = setup().await;

    operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "First".to_string(),
            tags: vec![],
        },
    )
    .await
    .unwrap();

    operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "Second".to_string(),
            tags: vec!["work".to_string()],
        },
    )
    .await
    .unwrap();

    let result = operations::list_remembers(
        &pool,
        operations::ListRemembersParams {
            offset: 0,
            limit: 50,
            tag: None,
        },
    )
    .await
    .unwrap();

    assert_eq!(result.total, 2);
    assert_eq!(result.items.len(), 2);
    assert_eq!(result.items[0].text, "Second");
    assert_eq!(result.items[1].text, "First");
}

#[tokio::test]
async fn test_list_remembers_empty() {
    let pool = setup().await;

    let result = operations::list_remembers(
        &pool,
        operations::ListRemembersParams {
            offset: 0,
            limit: 50,
            tag: None,
        },
    )
    .await
    .unwrap();

    assert!(result.items.is_empty());
    assert_eq!(result.total, 0);
}

#[tokio::test]
async fn test_list_remembers_by_tag() {
    let pool = setup().await;

    operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "Work item".to_string(),
            tags: vec!["work".to_string()],
        },
    )
    .await
    .unwrap();

    operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "Home item".to_string(),
            tags: vec!["home".to_string()],
        },
    )
    .await
    .unwrap();

    let result = operations::list_remembers(
        &pool,
        operations::ListRemembersParams {
            offset: 0,
            limit: 50,
            tag: Some("work".to_string()),
        },
    )
    .await
    .unwrap();

    assert_eq!(result.total, 1);
    assert_eq!(result.items[0].text, "Work item");
}

#[tokio::test]
async fn test_list_remembers_pagination() {
    let pool = setup().await;

    for i in 0..5 {
        operations::add_remember(
            &pool,
            operations::AddRememberParams {
                text: format!("Item {}", i),
                tags: vec![],
            },
        )
        .await
        .unwrap();
    }

    let page1 = operations::list_remembers(
        &pool,
        operations::ListRemembersParams {
            offset: 0,
            limit: 2,
            tag: None,
        },
    )
    .await
    .unwrap();

    assert_eq!(page1.total, 5);
    assert_eq!(page1.items.len(), 2);

    let page2 = operations::list_remembers(
        &pool,
        operations::ListRemembersParams {
            offset: 2,
            limit: 2,
            tag: None,
        },
    )
    .await
    .unwrap();

    assert_eq!(page2.total, 5);
    assert_eq!(page2.items.len(), 2);
    assert_ne!(page1.items[0].id, page2.items[0].id);
}

#[tokio::test]
async fn test_soft_delete_remember() {
    let pool = setup().await;

    let remember = operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "To delete".to_string(),
            tags: vec![],
        },
    )
    .await
    .unwrap();

    let deleted_text = operations::soft_delete_remember(&pool, remember.id.to_string())
        .await
        .unwrap();

    assert_eq!(deleted_text, "To delete");

    let result = operations::list_remembers(
        &pool,
        operations::ListRemembersParams {
            offset: 0,
            limit: 50,
            tag: None,
        },
    )
    .await
    .unwrap();

    assert!(result.items.is_empty());
}

#[tokio::test]
async fn test_restore_remember() {
    let pool = setup().await;

    let remember = operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "To restore".to_string(),
            tags: vec!["test".to_string()],
        },
    )
    .await
    .unwrap();

    operations::soft_delete_remember(&pool, remember.id.to_string())
        .await
        .unwrap();

    let restored = operations::restore_remember(&pool, remember.id.to_string())
        .await
        .unwrap();

    assert_eq!(restored.text, "To restore");
    assert!(restored.deleted_at.is_none());

    let result = operations::list_remembers(
        &pool,
        operations::ListRemembersParams {
            offset: 0,
            limit: 50,
            tag: None,
        },
    )
    .await
    .unwrap();

    assert_eq!(result.total, 1);
}

#[tokio::test]
async fn test_purge_remember() {
    let pool = setup().await;

    let remember = operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "To purge".to_string(),
            tags: vec![],
        },
    )
    .await
    .unwrap();

    let purged_text = operations::purge_remember(&pool, remember.id.to_string())
        .await
        .unwrap();

    assert_eq!(purged_text, "To purge");

    let result = operations::list_remembers(
        &pool,
        operations::ListRemembersParams {
            offset: 0,
            limit: 50,
            tag: None,
        },
    )
    .await
    .unwrap();

    assert!(result.items.is_empty());
}

#[tokio::test]
async fn test_delete_remember_invalid_uuid() {
    let pool = setup().await;

    assert!(
        operations::soft_delete_remember(&pool, "not-a-uuid".to_string())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn test_get_remember() {
    let pool = setup().await;

    let remember = operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "To get".to_string(),
            tags: vec!["test".to_string()],
        },
    )
    .await
    .unwrap();

    let fetched = operations::get_remember(&pool, remember.id.to_string())
        .await
        .unwrap();

    assert_eq!(fetched.id, remember.id);
    assert_eq!(fetched.text, "To get");
    assert_eq!(fetched.tags, vec!["test"]);
}

#[tokio::test]
async fn test_get_remember_not_found() {
    let pool = setup().await;

    assert!(
        operations::get_remember(&pool, "00000000-0000-0000-0000-000000000000".to_string())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn test_update_remember() {
    let pool = setup().await;

    let remember = operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "Original".to_string(),
            tags: vec!["old".to_string()],
        },
    )
    .await
    .unwrap();

    let updated = operations::update_remember(
        &pool,
        operations::UpdateRememberParams {
            id: remember.id.to_string(),
            text: Some("Updated".to_string()),
            tags: Some(vec!["new".to_string()]),
        },
    )
    .await
    .unwrap();

    assert_eq!(updated.text, "Updated");
    assert_eq!(updated.tags, vec!["new"]);
    assert_eq!(updated.id, remember.id);
}

#[tokio::test]
async fn test_update_remember_empty_text() {
    let pool = setup().await;

    let remember = operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "Original".to_string(),
            tags: vec![],
        },
    )
    .await
    .unwrap();

    assert!(
        operations::update_remember(
            &pool,
            operations::UpdateRememberParams {
                id: remember.id.to_string(),
                text: Some("".to_string()),
                tags: None,
            },
        )
        .await
        .is_err()
    );
}

#[tokio::test]
async fn test_search_remembers() {
    let pool = setup().await;

    operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "WiFi password is 1234".to_string(),
            tags: vec!["home".to_string()],
        },
    )
    .await
    .unwrap();

    operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "Car is at the garage".to_string(),
            tags: vec!["car".to_string()],
        },
    )
    .await
    .unwrap();

    let result = operations::search_remembers(
        &pool,
        operations::SearchRemembersParams {
            query: "WiFi".to_string(),
            offset: 0,
            limit: 20,
            tag: None,
        },
    )
    .await
    .unwrap();

    assert_eq!(result.total, 1);
    assert_eq!(result.items.len(), 1);
    assert_eq!(result.items[0].text, "WiFi password is 1234");
}

#[tokio::test]
async fn test_search_remembers_by_tag() {
    let pool = setup().await;

    operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "Work meeting".to_string(),
            tags: vec!["work".to_string()],
        },
    )
    .await
    .unwrap();

    operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "Home repair".to_string(),
            tags: vec!["home".to_string()],
        },
    )
    .await
    .unwrap();

    let result = operations::search_remembers(
        &pool,
        operations::SearchRemembersParams {
            query: "".to_string(),
            offset: 0,
            limit: 20,
            tag: Some("home".to_string()),
        },
    )
    .await
    .unwrap();

    assert_eq!(result.total, 1);
    assert_eq!(result.items[0].text, "Home repair");
}

#[tokio::test]
async fn test_search_remembers_empty() {
    let pool = setup().await;

    let result = operations::search_remembers(
        &pool,
        operations::SearchRemembersParams {
            query: "nonexistent".to_string(),
            offset: 0,
            limit: 20,
            tag: None,
        },
    )
    .await
    .unwrap();

    assert!(result.items.is_empty());
    assert_eq!(result.total, 0);
}

#[tokio::test]
async fn test_search_remembers_with_special_chars() {
    let pool = setup().await;

    operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "Price is $100 + tax".to_string(),
            tags: vec![],
        },
    )
    .await
    .unwrap();

    let result = operations::search_remembers(
        &pool,
        operations::SearchRemembersParams {
            query: "Price + tax".to_string(),
            offset: 0,
            limit: 20,
            tag: None,
        },
    )
    .await
    .unwrap();

    assert_eq!(result.items.len(), 1);
}

#[tokio::test]
async fn test_search_remembers_pagination() {
    let pool = setup().await;

    for i in 0..5 {
        operations::add_remember(
            &pool,
            operations::AddRememberParams {
                text: format!("Item {}", i),
                tags: vec![],
            },
        )
        .await
        .unwrap();
    }

    let result = operations::search_remembers(
        &pool,
        operations::SearchRemembersParams {
            query: "Item".to_string(),
            offset: 0,
            limit: 2,
            tag: None,
        },
    )
    .await
    .unwrap();

    assert_eq!(result.total, 5);
    assert_eq!(result.items.len(), 2);
}

#[tokio::test]
async fn test_full_crud_flow() {
    let pool = setup().await;

    let r1 = operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "Remember this".to_string(),
            tags: vec!["important".to_string()],
        },
    )
    .await
    .unwrap();

    let r2 = operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "Remember that".to_string(),
            tags: vec!["work".to_string()],
        },
    )
    .await
    .unwrap();

    let all = operations::list_remembers(
        &pool,
        operations::ListRemembersParams {
            offset: 0,
            limit: 50,
            tag: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(all.total, 2);

    let updated = operations::update_remember(
        &pool,
        operations::UpdateRememberParams {
            id: r1.id.to_string(),
            text: Some("Updated memory".to_string()),
            tags: Some(vec!["updated".to_string()]),
        },
    )
    .await
    .unwrap();
    assert_eq!(updated.text, "Updated memory");

    let found = operations::search_remembers(
        &pool,
        operations::SearchRemembersParams {
            query: "Updated".to_string(),
            offset: 0,
            limit: 20,
            tag: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(found.total, 1);

    let deleted_text = operations::soft_delete_remember(&pool, r2.id.to_string())
        .await
        .unwrap();
    assert_eq!(deleted_text, "Remember that");

    let all = operations::list_remembers(
        &pool,
        operations::ListRemembersParams {
            offset: 0,
            limit: 50,
            tag: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(all.total, 1);
    assert_eq!(all.items[0].text, "Updated memory");

    let restored = operations::restore_remember(&pool, r2.id.to_string())
        .await
        .unwrap();
    assert_eq!(restored.text, "Remember that");

    let all = operations::list_remembers(
        &pool,
        operations::ListRemembersParams {
            offset: 0,
            limit: 50,
            tag: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(all.total, 2);
}

#[tokio::test]
async fn test_soft_deleted_not_in_search() {
    let pool = setup().await;

    let remember = operations::add_remember(
        &pool,
        operations::AddRememberParams {
            text: "Searchable".to_string(),
            tags: vec![],
        },
    )
    .await
    .unwrap();

    operations::soft_delete_remember(&pool, remember.id.to_string())
        .await
        .unwrap();

    let result = operations::search_remembers(
        &pool,
        operations::SearchRemembersParams {
            query: "Searchable".to_string(),
            offset: 0,
            limit: 20,
            tag: None,
        },
    )
    .await
    .unwrap();

    assert_eq!(result.total, 0);
}
