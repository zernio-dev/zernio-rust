# UpdateCampaignConversionGoalsRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**stage** | Option<**bool**> | Send true to store this write as a staged change instead of applying it. The response is `202` with the change, and POST /v1/ads/changes/{changeId}/confirm applies it later. Cannot be combined with `validateOnly`. | [optional]
**goals** | Option<[**Vec<models::GoogleBiddableGoalInput>**](GoogleBiddableGoalInput.md)> |  | [optional]
**goal_config_level** | Option<**GoalConfigLevel**> |  (enum: CUSTOMER, CAMPAIGN) | [optional]
**custom_conversion_goal_id** | Option<**String**> | Custom goal to bid on, or null to clear | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


