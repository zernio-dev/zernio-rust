# ManagedPageConnection

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | **Status** | `approved` once ads can run as the Page; `pending` with the step left in `nextAction`. (enum: none, pending, approved, failed) | 
**page_id** | Option<**String**> |  | 
**instagram_account_id** | Option<**String**> | The Instagram account linked to the Page, when there is one. | 
**waiting_for** | Option<**WaitingFor**> | What a `pending` share waits for. Null otherwise. (enum: facebook_permission, business_settings_approval, page_portfolio, ) | 
**next_action** | [**models::ManagedPageConnectionNextAction**](ManagedPageConnectionNextAction.md) |  | 
**failure_reason** | Option<**String**> |  | 
**approved_at** | Option<**String**> |  | 
**checked_at** | Option<**String**> |  | 
**picked_automatically** | **bool** | Zernio chose the Page (the only one connected, or the one the account posts as most) rather than you naming it. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


