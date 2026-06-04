use serde::Serialize;
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub struct ApiResponse<T>
where
    T: Serialize,
{
    pub data: T,
    #[serde(rename = "traceId")]
    pub trace_id: String,
}

impl<T> ApiResponse<T>
where
    T: Serialize,
{
    pub fn new(data: T) -> Self {
        Self {
            data,
            trace_id: new_trace_id(),
        }
    }

    pub fn new_with_trace_id(data: T, trace_id: Uuid) -> Self {
        Self {
            data,
            trace_id: trace_id.to_string(),
        }
    }
}

pub fn new_trace_id() -> String {
    Uuid::new_v4().to_string()
}

pub fn new_trace_uuid() -> Uuid {
    Uuid::new_v4()
}
