# AutomationRunDetail

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**automation_id** | **String** |  | 
**kind** | **Kind** |  (enum: ad_rule, event, scheduled, sequence, comment, workflow) | 
**status** | **Status** | `live` while it runs or waits (a comment to DM run waiting for its follow gate is live). (enum: live, paused, completed, exited, failed) | 
**subject** | [**models::AutomationRunSubject**](AutomationRunSubject.md) |  | 
**started_at** | **String** |  | 
**ended_at** | **String** |  | 
**exit_reason** | **String** | Why an exited or failed run stopped, for example `handoff` (a flow handed the conversation to a person), `wait_expired`, `superseded`, `replied`, `unsubscribed` or `skipped`. | 
**error** | **String** |  | 
**steps** | [**models::AutomationRunSteps**](AutomationRunSteps.md) |  | 
**trace** | Option<[**Vec<models::AutomationRunDetailAllOfTrace>**](AutomationRunDetailAllOfTrace.md)> | Each step in order. Null where the run's store keeps no step by step record (runs on the automation engine keep where they are and how many steps they took). | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


