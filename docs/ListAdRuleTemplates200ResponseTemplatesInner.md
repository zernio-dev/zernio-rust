# ListAdRuleTemplates200ResponseTemplatesInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | **String** |  | 
**name** | **String** |  | 
**description** | **String** |  | 
**level** | [**models::AdRuleLevel**](AdRuleLevel.md) |  | 
**conditions** | [**models::AdRuleConditions**](AdRuleConditions.md) |  | 
**actions** | [**Vec<models::AdRuleAction>**](AdRuleAction.md) | Each type at most once, and at most one of `pause`, `activate`, `adjust_budget`, `adjust_bid`, `adjust_target`, `reallocate_budget`, `duplicate` and `edit_name`. | 
**goal** | **Goal** | What the template is for: stop waste, grow what works, act at set times, or only tell you. (enum: protect, scale, schedule, alert) | 
**schedule** | [**models::AdRuleSchedule**](AdRuleSchedule.md) |  | 
**cooldown_minutes** | **i32** |  | 
**platforms** | Option<**Vec<String>**> |  | 
**filters** | Option<[**Vec<models::AdRuleFiltersInner>**](AdRuleFiltersInner.md)> | Narrows the objects the rule checks. Every filter must hold. A campaign rule reads `name`, `campaign_id`, `goal`, `days_live`, `days_since_change`, `budget_level` and `channel_type`; an ad set rule all but `days_since_change`, plus `campaign_name` and `adset_id`; an ad rule also `adset_name` and `ad_id`.  A keyword rule reads `name` (the keyword text), `campaign_name`, `adset_name`, `campaign_id`, `adset_id`, `match_type` and `blocked_by_negative`. A search term rule reads those (`name` is the term) plus `search_term_status`.  | [optional]
**asks_for_campaigns** | Option<**bool**> | Always true when present. Present only on templates that act on every delivering campaign of the ad account: pick the campaigns (`campaignIds`) before saving the rule. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


