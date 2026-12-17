//! Search command handlers.

use crate::models::search::{SearchQuery, SearchResult, SearchSuggestion, SuggestionType};
use crate::commands::pipeline_state;

/// Execute a search query.
pub async fn query(handle_id: usize, query: SearchQuery) -> Result<Vec<SearchResult>, String> {
    pipeline_state::with_pipeline(|pipeline| {
        let limit = query.limit.unwrap_or(1000);
        let results = pipeline.search(handle_id, &query.query, limit);

        Ok(results.into_iter().map(|(line, score)| SearchResult {
            line,
            match_spans: vec![], // TODO: implement match highlighting
            score,
        }).collect())
    })
}

/// Get search suggestions for autocomplete.
pub async fn suggest(handle_id: usize, prefix: String) -> Result<Vec<SearchSuggestion>, String> {
    pipeline_state::with_pipeline(|_pipeline| {
        // Verify pipeline is initialized
        // Get field names from the index for suggestions
        // This is a simplified implementation
        let suggestions = vec![
            SearchSuggestion {
                text: format!("level:{}", prefix),
                r#type: SuggestionType::Field,
                count: 0,
            },
            SearchSuggestion {
                text: format!("msg:{}", prefix),
                r#type: SuggestionType::Field,
                count: 0,
            },
        ];

        Ok(suggestions)
    })
}