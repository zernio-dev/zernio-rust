# AdRuleAutomationCheck

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**automation_id** | **String** |  | 
**checked_at** | **String** |  | 
**outcome** | **Outcome** |  (enum: triggered, cooldown, daily_limit, no_match, failed, paused) | 
**evaluated** | **i32** | Objects judged. | 
**old_numbers_from** | Option<**String**> | When the numbers were last read from the ad network. Present only when that was over 24 hours before the check: such numbers count as unknown, except for a pause on spend, impressions or clicks already past their limit. | [optional]
**subjects** | [**Vec<models::AdRuleAutomationCheckSubjectsInner>**](AdRuleAutomationCheckSubjectsInner.md) |  | 
**actions** | [**Vec<models::AdRuleAutomationCheckActionsInner>**](AdRuleAutomationCheckActionsInner.md) |  | 
**notification** | [**models::AdRuleAutomationCheckNotification**](AdRuleAutomationCheckNotification.md) |  | 
**error** | Option<**String**> |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


