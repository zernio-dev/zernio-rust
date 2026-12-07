# ListCommentAutomationLogs200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**success** | Option<**bool**> |  | [optional]
**logs** | Option<[**Vec<models::CommentAutomationLog>**](CommentAutomationLog.md)> |  | [optional]
**pagination** | Option<[**models::ListWorkspaces200ResponsePagination**](ListWorkspaces200ResponsePagination.md)> |  | [optional]
**content_not_retained** | Option<**bool**> | Present, and true, when the owner keeps no comment content: the logs and miss samples carry no comment text. | [optional]
**misses** | Option<[**models::ListCommentAutomationLogs200ResponseMisses**](ListCommentAutomationLogs200ResponseMisses.md)> |  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


