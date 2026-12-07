# CtwaAdRequestBodyAdvantageAudience

## Enum Variants

| Name | Description |
|---- | -----|
| bool | Meta&#39;s Advantage+ audience expansion. &#x60;0&#x60; or &#x60;false&#x60; (default) keeps targeting strict; &#x60;1&#x60; or &#x60;true&#x60; lets Meta expand beyond the supplied targeting when its delivery system finds better matches. Booleans are sent to Meta as 1/0. Always sent on CREATE (Meta requires it).  With &#x60;1&#x60;, Meta takes &#x60;ageMin&#x60; only from 18 to 25 and fixes the maximum age at 65: a create with a higher &#x60;ageMin&#x60; or any &#x60;ageMax&#x60; below 65 answers 400 naming the field.  |
| i32 | Meta&#39;s Advantage+ audience expansion. &#x60;0&#x60; or &#x60;false&#x60; (default) keeps targeting strict; &#x60;1&#x60; or &#x60;true&#x60; lets Meta expand beyond the supplied targeting when its delivery system finds better matches. Booleans are sent to Meta as 1/0. Always sent on CREATE (Meta requires it).  With &#x60;1&#x60;, Meta takes &#x60;ageMin&#x60; only from 18 to 25 and fixes the maximum age at 65: a create with a higher &#x60;ageMin&#x60; or any &#x60;ageMax&#x60; below 65 answers 400 naming the field.  |

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


