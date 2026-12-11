# SupportRun

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**run_id** | **String** | Run id, a 24-character hex string. | 
**thread_id** | **String** | Conversation thread id. Send it back as `threadId` to ask a follow-up in the same thread. | 
**status** | **Status** | queued and running are in progress. needs_human means the assistant handed the question to a person instead of answering; when `supportTicket` is set, a Zernio teammate has been notified and will follow up by email. (enum: queued, running, completed, needs_human, failed) | 
**stop_reason** | Option<**StopReason**> | Why the run stopped. Null while it is in progress. (enum: answered, human_review, cost_cap, deadline, max_iterations, error, expired, ) | 
**question** | Option<**String**> | The question as asked, with leading and trailing whitespace trimmed. Null only on runs created before this field was added. | 
**answer** | Option<**String**> | The assistant's answer. Null while the run is in progress or when it failed. | 
**diagnosis** | Option<[**models::SupportRunDiagnosis**](SupportRunDiagnosis.md)> | The answer as structured fields you can route on. Null while in progress, when the run failed or went to a person (needs_human), or when no diagnosis could be produced. | 
**usage** | [**models::SupportRunUsage**](SupportRunUsage.md) |  | 
**cost_usd** | **f64** | The exact amount charged for the question, in USD, never above `maxCostUsd`. 0 for a failed run. | 
**max_cost_usd** | **f64** | The cost cap this run was started with, in USD. | 
**created_at** | **String** |  | 
**started_at** | Option<**String**> |  | 
**finished_at** | Option<**String**> |  | 
**support_ticket** | [**models::SupportRunSupportTicket**](SupportRunSupportTicket.md) |  | 
**poll_after_seconds** | Option<**i32**> | Seconds to wait before polling again. Present only while the run is queued or running. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


