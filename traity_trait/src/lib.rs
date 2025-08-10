use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, parse_quote, Attribute, Data, DeriveInput, Field, Ident};

fn convert_to_pascal(input:String) -> String{
    let mut word = String::from("TodoApp");

    let mut capitalize  = false;

    for (index, char) in input.chars().enumerate() {
        if index == 0 {
            capitalize = true;
        }
        else if char.to_string() == "_"{
            capitalize = true;
            continue;
        }

        if capitalize {
            let capitalized = &char.to_ascii_uppercase().to_string();
            word.push_str(capitalized);
            capitalize = false
        }
        else{
            word.push_str(&char.to_string());
        }
    }

    return word;
}

fn todo_app_impl(input: DeriveInput) -> Result<proc_macro2::TokenStream, syn::Error> {    
    let visibility = &input.vis;
    let data = &input.data;
    let ident = &input.ident;

    let mut renamed_fields:Vec<Field> = vec![];

    if let Data::Struct(struct_data) = data {
        let struct_fields = &struct_data.fields;

        renamed_fields = struct_fields.iter().map(|f|{

            let ident = f.ident.clone().expect("Error while getting ident");
            let old_name = ident.clone().to_string();

            let new_field_name = convert_to_pascal(old_name.clone());

            let rename_attr:Attribute = parse_quote!{
                #[serde(rename = #new_field_name)]
            };

            let attrs = vec![rename_attr];
            
            let new_ident = Ident::new(&old_name, ident.span());

            let new_field = Field{
                attrs,
                colon_token: f.colon_token,
                ident: Some(new_ident),
                mutability: f.mutability.clone(),
                ty: f.ty.clone(),
                vis: f.vis.clone()
            };

            new_field

        }).collect();
    }
    
    let token = quote! {
        #[derive(Serialize, Deserialize)]
        #visibility struct #ident {
            #(#renamed_fields),*
        }
    };

    Ok(token.into())
}

#[proc_macro_attribute]
pub fn todo_app(_args: TokenStream, input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    match todo_app_impl(input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}
