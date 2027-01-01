const SIGN_BEFORE_AN_ANNOTATION: char = '@';
const NAMESPACE_OF_ODATA: &str = "odata.";
const ANNOTATIONS_OF_DATAVERSE: [&str; 4] = [
    "Microsoft.Dynamics.CRM.associatednavigationproperty",
    "Microsoft.Dynamics.CRM.lookuplogicalname",
    "OData.Community.Display.V1.AttributeName",
    "OData.Community.Display.V1.FormattedValue",
];
const ANNOTATIONS_OF_A_PROPERTY: [&str; 17] = [
    "associationLink",
    "associationLinkUrl",
    "bind",
    "collectionAnnotations",
    "context",
    "count",
    "delta",
    "etag",
    "mediaContentType",
    "mediaETag",
    "mediaEditLink",
    "mediaEtag",
    "mediaReadLink",
    "navigationLink",
    "navigationLinkUrl",
    "nextLink",
    "type",
];

#[must_use]
pub fn without_the_annotation(name: &str) -> &str {
    let Some((property, annotation)) = name.split_once(SIGN_BEFORE_AN_ANNOTATION) else {
        return name;
    };
    let is_annotated = if ANNOTATIONS_OF_DATAVERSE.contains(&annotation) {
        property.split('.').all(is_an_identifier)
    } else {
        is_an_annotation_of_odata(annotation) && is_an_identifier(property)
    };
    if is_annotated { property } else { name }
}

fn is_an_annotation_of_odata(text: &str) -> bool {
    let word = text.strip_prefix(NAMESPACE_OF_ODATA).unwrap_or(text);
    ANNOTATIONS_OF_A_PROPERTY.contains(&word)
}

fn is_an_identifier(text: &str) -> bool {
    text.starts_with(|first: char| first.is_alphabetic() || first == '_')
        && text
            .chars()
            .all(|sign| sign.is_alphanumeric() || sign == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_of_a_property_loses_the_annotation_that_odata_gives_it() {
        for annotation in [
            "odata.associationLink",
            "odata.associationLinkUrl",
            "odata.bind",
            "odata.context",
            "odata.count",
            "odata.mediaContentType",
            "odata.mediaETag",
            "odata.mediaEditLink",
            "odata.mediaEtag",
            "odata.mediaReadLink",
            "odata.navigationLink",
            "odata.navigationLinkUrl",
            "odata.nextLink",
            "odata.type",
            "collectionAnnotations",
            "count",
            "delta",
            "etag",
            "nextLink",
        ] {
            for property in ["pedidos", "_dono_value", "Endereço2"] {
                let name = format!("{property}@{annotation}");
                assert_eq!(without_the_annotation(&name), property, "{name}");
            }
        }
    }

    #[test]
    fn a_column_of_dataverse_may_have_the_name_of_its_table_before_it() {
        for annotation in [
            "Microsoft.Dynamics.CRM.associatednavigationproperty",
            "Microsoft.Dynamics.CRM.lookuplogicalname",
            "OData.Community.Display.V1.AttributeName",
            "OData.Community.Display.V1.FormattedValue",
        ] {
            for column in ["situacao", "_dono_value", "contato.situacao", "a.b._c"] {
                let name = format!("{column}@{annotation}");
                assert_eq!(without_the_annotation(&name), column, "{name}");
            }
            for column in ["", ".situacao", "contato.", "a..b", "ana-souza", "7a"] {
                let name = format!("{column}@{annotation}");
                assert_eq!(without_the_annotation(&name), name);
            }
        }
    }

    #[test]
    fn any_other_name_stays_whole() {
        for name in [
            "",
            "@",
            "pedidos",
            "@odata.count",
            "@count",
            "pedidos@",
            "pedidos@odata.",
            "pedidos@odata.exemplo",
            "pedidos@odata.id",
            "pedidos@loja.exemplo",
            "pedidos@odata.count.exemplo",
            "pedidos@odata.odata.count",
            "pedidos@Count",
            "pedidos@OData.Community.Display.V1.",
            "pedidos@Microsoft.Dynamics.CRM.outra",
            "pedidos@microsoft.dynamics.crm.exemplo",
            "ana.souza@odata.count",
            "ana+1@odata.count",
            "7pedidos@odata.count",
            "ana@loja.exemplo@odata.count",
            "pedidos @odata.count",
            "Orders@com.example.display.style#simple",
        ] {
            assert_eq!(without_the_annotation(name), name);
        }
    }
}
