# AutomationEventActionStepOneOf3

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**id** | Option<**String**> |  | [optional]
**r#type** | **Type** |  (enum: webhook.call) | 
**url** | **String** | An http or https URL. Without a scheme (`example.com/hook`) it is saved with `https://`. | 
**method** | Option<**Method**> |  (enum: GET, POST, PUT, PATCH, DELETE) | [optional][default to Post]
**headers** | Option<**std::collections::HashMap<String, String>**> |  | [optional]
**body** | Option<**String**> | May read `{{event.<fact>}}`. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


