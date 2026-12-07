# AutomationOneOf

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | **String** |  | 
**status** | **Status** | Only a sequence or a flow can be a draft. (enum: draft, active, paused) | 
**trigger** | [**models::AutomationScheduleTrigger**](AutomationScheduleTrigger.md) |  | 
**subjects** | [**models::AutomationSubjects**](AutomationSubjects.md) |  | 
**conditions** | [**models::AdRuleConditions**](AdRuleConditions.md) |  | 
**alert** | Option<[**models::AutomationAlert**](AutomationAlert.md)> |  | [optional]
**steps** | [**Vec<models::AutomationStep>**](AutomationStep.md) |  | 
**limits** | Option<[**models::AutomationLimits**](AutomationLimits.md)> |  | [optional]
**id** | **String** |  | 
**kind** | **Kind** |  (enum: ad_rule) | 
**version** | **String** | Send it back as `If-Match` when editing, so an edit made after someone else saved is refused. | 
**last_check_at** | **String** | Null until an ad rule first checks. Always null for every other kind; the checks of event and scheduled automations list when they ran. | 
**next_check_at** | **String** | Null while paused. Always null for every kind but ad rules. | 
**created_at** | **String** |  | 
**updated_at** | **String** |  | 
**template** | Option<[**models::AutomationRecordTemplate**](AutomationRecordTemplate.md)> |  | [optional]
**graph** | Option<[**models::AutomationGraph**](AutomationGraph.md)> |  | [optional]
**timezone** | Option<**String**> | The IANA timezone `trigger.times` and `trigger.quietHours` run in. `UTC` when the ad account has no stored timezone. Null when the trigger has neither (an interval alone). | 
**timezone_source** | Option<**TimezoneSource**> | `ad_account` when `timezone` is the ad account's own timezone, `default_utc` when the ad account has none stored so the schedule runs in UTC. Null with a null `timezone`. (enum: ad_account, default_utc, ) | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


