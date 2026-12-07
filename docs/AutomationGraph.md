# AutomationGraph

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**triggers** | [**Vec<models::AutomationGraphTriggersInner>**](AutomationGraphTriggersInner.md) | One trigger. Its `type` is the kind's `trigger.type`; `config` holds the rest of the trigger, and `subjects` for a schedule. | 
**nodes** | [**Vec<models::AutomationGraphNodesInner>**](AutomationGraphNodesInner.md) |  | 
**edges** | [**Vec<models::AutomationGraphEdgesInner>**](AutomationGraphEdgesInner.md) |  | 
**entry** | **Vec<String>** | The node runs start at. | 
**limits** | [**models::AutomationGraphLimits**](AutomationGraphLimits.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


