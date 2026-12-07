# CheckTrackingSiteTag200ResponseFailure

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**reason** | **Reason** | `status`: the page answered with an error status. `timeout`: no answer within 8 seconds. `off-site-redirect`: the page redirects to another domain. `unreachable`: no answer at all. (enum: status, timeout, off-site-redirect, unreachable) | 
**status** | Option<**i32**> | The HTTP status for `status`. | 
**redirect_host** | Option<**String**> | The host the page redirects to for `off-site-redirect`. | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


