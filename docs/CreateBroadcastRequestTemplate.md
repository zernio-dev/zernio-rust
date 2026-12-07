# CreateBroadcastRequestTemplate

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**name** | Option<**String**> |  | [optional]
**language** | Option<**String**> |  | [optional]
**components** | Option<**Vec<std::collections::HashMap<String, serde_json::Value>>**> | Optional. Without it, variableMapping fills the template body. In send shape, a parameter text of \"{{1}}\" is filled per recipient from variableMapping position \"1\". An unmapped {{n}} is refused with 400. | [optional]
**variable_mapping** | Option<[**std::collections::HashMap<String, models::CreateBroadcastRequestTemplateVariableMappingValue>**](CreateBroadcastRequestTemplateVariableMappingValue.md)> | Maps template variable positions (\"1\", \"2\") to contact fields or static values. Resolved per recipient at send time: {\"1\": {\"field\": \"name\"}} fills {{1}} with each contact name (or \"there\" when it has none). | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


