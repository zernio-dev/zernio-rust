# AdIssues

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**issues_info** | Option<[**Vec<models::AdIssuesIssuesInfoInner>**](AdIssuesIssuesInfoInner.md)> | Meta only. The ad's `issues_info` from the last Meta read whose issues Zernio stored: at most 10 issues, each text cut to 500 characters, with credentials redacted. A field Meta left out is absent.  It can include ad set and account level issues (see `level`), which are not necessarily why an ad was rejected.  Returned by `GET /v1/ads`, `GET /v1/ads/{adId}`, the ad of the boost and update responses and the ads of `POST /v1/ads/create`. An ad with `synced: false` carries the issues just read from Meta, and nothing is stored.  `null` when that read found no issues, when no read has stored them yet, and on every other network.  The sync adds no Meta request for this. Its recurring walk reads ads Meta lists as changed, plus the ads of changed campaigns and ad sets. An existing ad fills in when one of those reads, or a single-ad read, covers it.  A resolved issue can stay here until a later read of the ad finds none, so `null` or a listed issue is not a live answer. Read `GET /v1/ads/{adId}/review` for the issues Meta reports now.  | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


