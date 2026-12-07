# StagedAdChangeDiffInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**field** | **String** | The dotted path of the value in the request body. | 
**before** | Option<**serde_json::Value**> |  | 
**after** | Option<**serde_json::Value**> |  | 
**before_available** | **bool** | False when `before` is unknown: the live read of the object does not return this field, or the change creates the object. The field is still staged. | 
**added** | Option<**Vec<serde_json::Value>**> | Only on a list of plain values (strings or numbers) with `beforeAvailable` true: the values in `after` that are not in `before`. Order is ignored. | [optional]
**removed** | Option<**Vec<serde_json::Value>**> | Only on a list of plain values (strings or numbers) with `beforeAvailable` true: the values in `before` that are not in `after`. Order is ignored. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


