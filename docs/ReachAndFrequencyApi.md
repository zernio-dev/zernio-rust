# \ReachAndFrequencyApi

All URIs are relative to *https://zernio.com/api*

Method | HTTP request | Description
------------- | ------------- | -------------
[**cancel_rf_reservation**](ReachAndFrequencyApi.md#cancel_rf_reservation) | **DELETE** /v1/ads/rf-predictions/{predictionId} | Cancel reach-frequency booking
[**create_rf_prediction**](ReachAndFrequencyApi.md#create_rf_prediction) | **POST** /v1/ads/rf-predictions | Create reach-frequency prediction
[**get_rf_prediction**](ReachAndFrequencyApi.md#get_rf_prediction) | **GET** /v1/ads/rf-predictions/{predictionId} | Get reach-frequency prediction
[**reserve_rf_prediction**](ReachAndFrequencyApi.md#reserve_rf_prediction) | **POST** /v1/ads/rf-predictions/{predictionId}/reserve | Reserve reach-frequency inventory



## cancel_rf_reservation

> cancel_rf_reservation(prediction_id, account_id, ad_account_id)
Cancel reach-frequency booking

Cancels a Meta reach and frequency reservation, releasing its locked price and inventory.  Unreserved predictions expire on their own. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**prediction_id** | **String** |  | [required] |
**account_id** | **String** |  | [required] |
**ad_account_id** | **String** |  | [required] |

### Return type

 (empty response body)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## create_rf_prediction

> models::CreateRfPrediction201Response create_rf_prediction(create_rf_prediction_request)
Create reach-frequency prediction

Quotes the reach or budget for a Meta reach and frequency campaign over a date range, without buying anything.  This is a QUOTE: nothing is bought and no ad entities are created. Provide a date range plus exactly one of:  - `budgetAmount`: Meta predicts reach - `reach`: Meta predicts the budget  The response carries the estimate and its allowed bounds (min/max budget and reach).  ### Buying  Predictions expire on their own. To buy:  1. Reserve one via POST /v1/ads/rf-predictions/{predictionId}/reserve. 2. Pass the RESERVED id to POST /v1/ads/create with `buyingType: \"RESERVED\"`.  ### Placements  Reservation campaigns reject automatic placements.  - Top-level `placements` wins. - When it is omitted, `targeting.placements` is used. - When neither is set, placements default to Facebook feed (+ Instagram stream when a linked IG professional account resolves).  Instagram placements require that IG account. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**create_rf_prediction_request** | [**CreateRfPredictionRequest**](CreateRfPredictionRequest.md) |  | [required] |

### Return type

[**models::CreateRfPrediction201Response**](createRfPrediction_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## get_rf_prediction

> models::CreateRfPrediction201Response get_rf_prediction(prediction_id, account_id, ad_account_id)
Get reach-frequency prediction

Shows a Meta reach and frequency prediction, with its estimate and status. 

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**prediction_id** | **String** |  | [required] |
**account_id** | **String** |  | [required] |
**ad_account_id** | **String** |  | [required] |

### Return type

[**models::CreateRfPrediction201Response**](createRfPrediction_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: Not defined
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)


## reserve_rf_prediction

> models::ReserveRfPrediction201Response reserve_rf_prediction(prediction_id, start_gohighlevel_audience_sync_request_targets_inner)
Reserve reach-frequency inventory

Locks the quoted price and inventory of a Meta reach and frequency prediction so you can launch a campaign on it.  Locks the quoted price + inventory until the returned `expiresAt` and mints a NEW prediction id. Pass that RESERVED id (not the original) as `rfPredictionId` on POST /v1/ads/create. Release an unused reservation via DELETE.

### Parameters


Name | Type | Description  | Required | Notes
------------- | ------------- | ------------- | ------------- | -------------
**prediction_id** | **String** |  | [required] |
**start_gohighlevel_audience_sync_request_targets_inner** | [**StartGohighlevelAudienceSyncRequestTargetsInner**](StartGohighlevelAudienceSyncRequestTargetsInner.md) |  | [required] |

### Return type

[**models::ReserveRfPrediction201Response**](reserveRfPrediction_201_response.md)

### Authorization

[bearerAuth](../README.md#bearerAuth)

### HTTP request headers

- **Content-Type**: application/json
- **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

