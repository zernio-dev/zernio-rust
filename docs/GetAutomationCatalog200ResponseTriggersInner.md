# GetAutomationCatalog200ResponseTriggersInner

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**kind** | **Kind** |  (enum: ad_rule, event, scheduled, sequence, comment, workflow) | 
**group** | **Group** | Where a trigger picker files it: the same groups as the template marketplace. (enum: social, messaging, ads) | 
**resource_group** | Option<**ResourceGroup**> | The API key resource group its kind needs to create one. (enum: messages, ads, ) | 
**r#type** | **String** | `schedule`, `enrollment`, a comment door such as `comment.keyword` (comment to DM), a flow trigger such as `inbound_message`, or the Zernio event name. | 
**label** | **String** | Its short name, such as `Ad rule schedule`. | 
**description** | **String** | One line on when it starts and what the automation does then. | 
**subject** | Option<**String**> | What an event is about, such as `post` or `account`. | [optional]
**scope** | Option<**serde_json::Value**> | Which of `profileId`, `accountId`, `accountIds` and `platformPostId` the trigger needs. | [optional]
**platforms** | Option<**Vec<String>**> | The platforms a sequence, comment to DM or flow trigger runs on. | [optional]
**or_triggers** | Option<**Vec<String>**> | The trigger types that can be added as `orTriggers` beside this one, so a DM with the keywords also starts it. | [optional]
**facts** | Option<[**Vec<models::GetAutomationCatalog200ResponseTriggersInnerFactsInner>**](GetAutomationCatalog200ResponseTriggersInnerFactsInner.md)> | The facts a `filter` can compare, for an event trigger. | [optional]
**subjects** | Option<**Vec<serde_json::Value>**> | Scheduled trigger only: what it can check (`post`), with the facts of each. | [optional]
**every** | Option<**Vec<String>**> |  | [optional]
**times** | Option<**serde_json::Value**> | Ad rule trigger only: the weekly set times it takes. | [optional]
**filter_operators** | Option<**Vec<String>**> |  | [optional]
**steps** | **Vec<String>** | The step types allowed after the trigger. For an event, only those its subject can reach. | 
**boost** | Option<**serde_json::Value**> | Scheduled trigger only: the platforms, goals, most days and most boosts a day of `ads.boost_post`. | [optional]
**limits** | Option<**Vec<String>**> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


