# ScheduledAutomationCheckActionsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**r#type** | **Type** |  (enum: notify.send, ads.boost_post, messages.send, workflows.start, sequences.enroll, webhook.call, contacts.tag) | 
**status** | **Status** | `unknown` when the platform never answered, so the outcome is not known. (enum: pending, applied, skipped, failed, unknown) | 
**reason** | **String** |  | 
**post_id** | Option<**String**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


