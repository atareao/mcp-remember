pub mod add_remember;
pub mod delete_remember;
pub mod get_remember;
pub mod list_remembers;
pub mod purge_remember;
pub mod restore_remember;
pub mod search_remembers;
pub mod update_remember;

pub use add_remember::AddRemember;
pub use delete_remember::DeleteRemember;
pub use get_remember::GetRemember;
pub use list_remembers::ListRemembers;
pub use purge_remember::PurgeRemember;
pub use restore_remember::RestoreRemember;
pub use search_remembers::SearchRemembers;
pub use update_remember::UpdateRemember;

use rust_mcp_sdk::tool_box;

tool_box!(
    RememberTools,
    [
        AddRemember,
        ListRemembers,
        DeleteRemember,
        SearchRemembers,
        GetRemember,
        UpdateRemember,
        PurgeRemember,
        RestoreRemember
    ]
);
