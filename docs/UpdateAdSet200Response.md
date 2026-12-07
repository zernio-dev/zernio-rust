# UpdateAdSet200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**validate_only** | Option<**bool**> | Present and true when the request was sent with validateOnly: nothing was changed. The other fields of a real update are then absent. | [optional]
**results** | Option<[**Vec<models::AdWriteValidationResult>**](AdWriteValidationResult.md)> | validateOnly only: one entry, the object Meta validated. | [optional]
**message** | Option<**String**> | validateOnly only: what was validated. | [optional]
**budget** | Option<[**models::AdBudget**](AdBudget.md)> |  | [optional]
**budget_level** | Option<**BudgetLevel**> |  (enum: adset) | [optional]
**status** | Option<**Status**> | As in PUT /v1/ads/ad-sets/{adSetId}/status: delivery derived from the switches read back. (enum: active, paused) | [optional]
**platform_ad_set_status** | Option<**String**> | The ad set's status read back from the platform, as in PUT /v1/ads/ad-sets/{adSetId}/status (Meta returns the ad set's effective_status, Reddit the ad group's configured_status); null when it could not be read. | [optional]
**platform_campaign_status** | Option<**String**> |  | [optional]
**status_read_at** | Option<**String**> |  | [optional]
**status_updated** | Option<**StatusUpdated**> | 1 when the ad set's switch was written. (enum: 0, 1) | [optional]
**status_skipped** | Option<**StatusSkipped**> | 1 when a live read showed it already in the requested state. (enum: 0, 1) | [optional]
**status_skipped_reasons** | Option<**Vec<String>**> |  | [optional]
**bid_strategy** | Option<[**models::BidStrategy**](BidStrategy.md)> |  | [optional]
**bid_amount** | Option<**f64**> |  | [optional]
**roas_average_floor** | Option<**f64**> |  | [optional]
**platform_specific_data** | Option<**serde_json::Value**> |  | [optional]
**targeting** | Option<**serde_json::Value**> | Present when `placements` or `targeting` was sent. The ad set's full targeting as written, in the platform's own vocabulary (Meta or Reddit snake_case). Stored as the ad set's `targeting`.  - Meta stores the same object on its ads. - Reddit stores it on its ads in the create vocabulary (`countries`, `communities`, ...), as GET /v1/ads/ad-sets/{adSetId}/targeting returns it. | [optional]
**start_date** | Option<**String**> | Reddit: the start_time written, a UTC instant. Present when `startDate` was sent. | [optional]
**end_date** | Option<**String**> | Reddit: the end_time written, a UTC instant, or null when the end date was removed. Present when `endDate` was sent. | [optional]
**name** | Option<**String**> | The new ad set name. Present when `name` was sent. | [optional]
**value_rule_set_id** | Option<**String**> | Meta only. The value rule set attached. Present when `valueRuleSetId` was sent. | [optional]
**value_rules_applied** | Option<**bool**> | Meta only. Whether value rules apply to the ad set. Present when `valueRulesApplied` was sent. | [optional]
**smart_targeting** | Option<**std::collections::HashMap<String, serde_json::Value>**> | TikTok only. The smart targeting switches written. Present when `smartTargeting` was sent. | [optional]
**placements** | Option<**serde_json::Value**> |  | [optional]
**dsa_beneficiary** | Option<**String**> | Meta only. The beneficiary written. Present when `dsaBeneficiary` was sent. | [optional]
**dsa_payor** | Option<**String**> | Meta only. The payor written. Present when `dsaPayor` was sent. | [optional]
**regional_regulated_categories** | Option<**Vec<String>**> | Meta only. The regional regulated categories written. Present when sent. | [optional]
**regional_regulation_identities** | Option<**std::collections::HashMap<String, String>**> | Meta only. The regional regulation identities written. Present when sent. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


