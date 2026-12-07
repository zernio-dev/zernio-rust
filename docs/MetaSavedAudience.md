# MetaSavedAudience

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> | Meta saved audience id. | [optional]
**name** | Option<**String**> |  | [optional]
**description** | Option<**String**> |  | [optional]
**approximate_count_lower_bound** | Option<**i32**> | Meta's estimated lower bound on reach. | [optional]
**approximate_count_upper_bound** | Option<**i32**> | Meta's estimated upper bound on reach. | [optional]
**run_status** | Option<**String**> | Meta's run_status: whether the saved audience is active or deleted. | [optional]
**sentence_lines** | Option<**Vec<serde_json::Value>**> | Meta's human-readable targeting summary lines, passed through as Meta returns them. | [optional]
**targeting** | Option<**std::collections::HashMap<String, serde_json::Value>**> | The Meta targeting spec saved in the audience, in Meta's own snake_case shape. Send it as `rawTargeting` on `POST /v1/ads/create` to target an ad set at this audience. | [optional]
**created_at** | Option<**String**> | Meta's time_created. | [optional]
**updated_at** | Option<**String**> | Meta's time_updated. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


