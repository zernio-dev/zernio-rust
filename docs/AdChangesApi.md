# \AdChangesApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**confirm_ad_change**](AdChangesApi.md#confirm_ad_change) | **POST** /v1/ads/changes/{changeId}/confirm | Confirm a staged ad change
[**discard_ad_change**](AdChangesApi.md#discard_ad_change) | **DELETE** /v1/ads/changes/{changeId} | Discard a staged ad change
[**get_ad_change**](AdChangesApi.md#get_ad_change) | **GET** /v1/ads/changes/{changeId} | Get a staged ad change
[**list_ad_changes**](AdChangesApi.md#list_ad_changes) | **GET** /v1/ads/changes | List staged ad changes
[**restage_ad_change**](AdChangesApi.md#restage_ad_change) | **POST** /v1/ads/changes/{changeId}/restage | Stage a failed ad change again
[**update_ad_change**](AdChangesApi.md#update_ad_change) | **PATCH** /v1/ads/changes/{changeId} | Edit or refresh a staged ad change



## confirm_ad_change

> std::collections::HashMap<String, serde_json::Value> confirm_ad_change(change_id)
Confirm a staged ad change

Applies a staged change and returns what the direct write returns: the response body of the route the change was staged on.  The caller needs the same access to the object as for the direct write, and the checks of that write run here, including the live ads allowance.  ### Changed since staging  Before writing, the object is read from the ad network again and compared with what it held when the change was staged.  If it changed in between, nothing is written and the answer is `409` `change_target_changed` with the current values in `details.current`. The change stays `staged` and reads `stale: true`. Refresh it with PATCH /v1/ads/changes/{changeId}, or discard it and stage the change again from those values.  A change of type `operation` has no such check: its request is sent through its own route as it was stored.  After a confirm, the other staged changes on the same object are read again, so confirming one of two changes on an object does not refuse the other.  ### Retrying  A change is applied at most once. Confirming a change that is already `confirmed` returns its stored result again. A change that failed answers `409` `change_not_staged`: stage a new one.  A refusal before anything is written leaves the change `staged`, so the confirm can be sent again: `403` `ads_allowance_exceeded`, a `429` from Zernio's own limits, or a read that got no answer.  A write that was sent and got no answer ends the change as `failed` with `change_outcome_unknown`: check the object on the ad network before you stage it again. Any other failed write ends the change as `failed` with its error.  ### Creates  A staged create is sent once. The ad network checks at confirm whatever it did not check at staging, and media is fetched here. A create that fails ends as `failed` and is not retried: `error.details` keeps what the create reported about objects it had already made. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**change_id** | **String** | The id of the staged change. | [required] |

### Return type

[**std::collections::HashMap<String, serde_json::Value>**](serde_json::Value.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## discard_ad_change

> discard_ad_change(change_id)
Discard a staged ad change

Deletes a change that is still staged. Nothing was written to the ad network, so there is nothing to undo.  A change that was already confirmed or has failed cannot be discarded. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**change_id** | **String** | The id of the staged change. | [required] |

### Return type

 (empty response body)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_ad_change

> models::GetAdChange200Response get_ad_change(change_id)
Get a staged ad change

Returns one ad change with its before/after diff. A change is created by sending a supported ad write with `stage: true`.  Campaign, ad set and ad edits, status changes and creates stage with a live read and a diff against the current values.  Every other write listed under `request.operation` stages as its request. Send `stage: true` in its body, or `?stage=true` on a write without a body. The answer is `202` with the change.  A staged change expires 30 days after it was staged, and at once when its connection is disconnected, the member who staged it leaves or deletes their account, or the workspace is deleted. It is then no longer readable.  A confirmed or failed change stays readable for 7 days, a failed create for 30 days. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**change_id** | **String** | The id of the staged change. | [required] |

### Return type

[**models::GetAdChange200Response**](getAdChange_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## list_ad_changes

> models::ListAdChanges200Response list_ad_changes(status, account_id, platform, r#type, created_by, limit, cursor)
List staged ad changes

Lists the ad changes waiting to be confirmed or discarded, newest first. With `status=failed` it lists the changes a confirm could not apply, each with its error, until they are deleted (7 days, 30 for a failed create). A confirmed change is not listed; read it by id.  Each item is a summary without the diff. Read one change to get its before/after values. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**status** | Option<**String**> | Which changes to list. |  |[default to staged]
**account_id** | Option<**String**> | Only the changes of this connected account. |  |
**platform** | Option<**String**> | Only the changes on this ad platform, as the change names it (for example `facebook` or `google`). |  |
**r#type** | Option<**String**> | Only the changes of this type. |  |
**created_by** | Option<**String**> | Only the changes this user staged. |  |
**limit** | Option<**i32**> | How many changes to return. |  |[default to 50]
**cursor** | Option<**String**> | The `nextCursor` of the previous page, unchanged. |  |

### Return type

[**models::ListAdChanges200Response**](listAdChanges_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## restage_ad_change

> models::GetAdChange200Response restage_ad_change(change_id, restage_ad_change_request)
Stage a failed ad change again

Makes a new staged change from a change that failed at confirm. Nothing is written to the ad network.  The new change holds the same request. It is checked for the calling user, and an edit is read against the current values of its object. The failed change stays readable until it is deleted, with `restaged: true`.  ### A change that may have made objects  The new change sends the same request again at confirm. A failed create may have made part of its objects on the ad network, and they would be made a second time.  Such a change answers `409` with `param: \"acknowledge\"`. `details.leftBehind` lists the objects the failure left, and `details.outcomeUnknown` is true when nothing tells what was made. Send `acknowledge: true` to stage it again anyway.  A failed create that left nothing behind is staged again without it.  ### Refused  A change that did not fail, a failed change that was already staged again, and a change whose kept uploads were deleted or moved to an earlier restage answer `409`. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**change_id** | **String** | The id of the failed change. | [required] |
**restage_ad_change_request** | Option<[**RestageAdChangeRequest**](RestageAdChangeRequest.md)> |  |  |

### Return type

[**models::GetAdChange200Response**](getAdChange_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## update_ad_change

> models::GetAdChange200Response update_ad_change(change_id, request_body)
Edit or refresh a staged ad change

Replaces the request body of a staged change, or reads its object again when no body is sent. The change keeps its id. Nothing is written to the ad network.  ### Edit  Send the new body: the same kind of body as the route the change was staged on, without `stage`. It passes the checks of staging again for the calling user. The object is read again, so the diff and the changed-since check start from its current values.  A change of type `operation` stores a whole request. Its new body goes through the route of that write, which checks it as a new staged request. The path and the query stay as they were staged.  Such an edit answers what that route answers when it refuses the body, and the change stays as it was. A request without a body has nothing to edit (`409`).  Two edits of one change sent at once never both store: the second answers `409` `invalid_resource_state`, and the change keeps the first. Read it again and send the edit again.  ### Refresh  Send no body. The object is read again with the body the change already holds. Use it on a change that reads `stale: true` after a confirm answered `409` `change_target_changed`: once refreshed it can be confirmed. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**change_id** | **String** | The id of the staged change. | [required] |
**request_body** | Option<[**std::collections::HashMap<String, serde_json::Value>**](SerdeJson__Value.md)> |  |  |

### Return type

[**models::GetAdChange200Response**](getAdChange_200_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

