# GetConversionPaths200ResponsePathsInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**steps** | Option<**Vec<String>**> | Each touch as its kind, `kind:platform` when it named a campaign, or `ai_assistant:<assistant>` for a visit an AI assistant sent (`ai_assistant:chatgpt`). | [optional]
**conversions** | Option<**i32**> |  | [optional]
**sales** | Option<**i32**> | How many were purchases. | [optional]
**revenue** | Option<**f64**> | The value of the purchases, as sent. | [optional]
**avg_days** | Option<**f64**> | Average days from the first touch to the conversion. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


