#include <stdio.h>
#include <stdlib.h>
#include <stdbool.h>
#include <stdint.h>
#include <string.h>
#include <wc-api.h>


Part** mock_part( void ){
uint64_t q = 123;
    uint64_t status = 1;
    char* mpn = "OP07BRZ";
    char* mfg = "Analog Devices";
    char* ptype = "opamp";

    //Part** part = malloc(sizeof(Part*));
    Part** part = new_part(q, status, mpn, mfg, ptype);

    if( !part_add_info( part, "GBP", "600 kHz" ) ){
        printf("Failed to add info field 1\n");
        return NULL;
    }
    if( !part_add_info( part, "Input Bias Current", "1.8 nA" ) ){
        printf("Failed to add info field 2\n");
        return NULL;
    }
    if( !part_add_info( part, "Input Voltage Offset", "60 µV" ) ){
        printf("Failed to add info field 3\n");
        return NULL;
    }
    if( !part_add_info( part, "Package", "8-SOIC" ) ){
        printf("Failed to add info field\n");
        return NULL;
    }

    /* Add inventory location */
    if( !part_add_dist( part, "DigiKey", "296-14626-6-ND")){
        printf("Failed to create digikey distributor in part\n");
        return NULL;
    }

    if( !part_dist_add_pb(part, "DigiKey", 0.38, 1)){
        printf("Failed to add price break 1 to digikey distributor\n");
        return NULL;
    }

    if( !part_dist_add_pb(part, "DigiKey", 0.263, 10)){
        printf("Failed to add price break 10 to digikey distributor\n");
        return NULL;
    }

    if( !part_dist_add_pb(part, "DigiKey", 0.2344, 25)){
        printf("Failed to add price break 25 to digikey distributor\n");
        return NULL;
    }

    if( !part_dist_add_pb(part, "DigiKey", 0.2024, 100)){
        printf("Failed to add price break 100 to digikey distributor\n");
        return NULL;
    }

    if( !part_dist_add_pb(part, "DigiKey", 0.18724, 250)){
        printf("Failed to add price break 250 to digikey distributor\n");
        return NULL;
    }

    if( !part_dist_add_pb(part, "DigiKey", 0.17806, 500)){
        printf("Failed to add price break 500 to digikey distributor\n");
        return NULL;
    }

    if( !part_dist_add_pb(part, "DigiKey", 0.17051, 1000)){
        printf("Failed to add price break 1000 to digikey distributor\n");
        return NULL;
    }

    if( !part_add_inv(part, 1, q)){
        printf("Failed to add inventory location\n");
        return NULL;
    }
    return part;
}

bool test_json_parsing(void) {
    Part **part = mock_part();

    char** json = malloc( sizeof(char*) );
    size_t json_len = part_to_json( part, json );

    printf("Json size: %lu\nJson data: %s\n", json_len, *json);

    Part** json_part = part_from_json(json);


    /* Add part to cache */

    free_part( part );

    if( json_part != NULL && *json_part != NULL){
		
        /* Get an info field data point */
        char** info;// = malloc( sizeof( char* ));
		info = part_get_info_val( json_part, "GBP");
		if( info != NULL ){
        	printf("GBP: %s\n", *info);
		}
		free_string( info );

        printf("Info fields: \n");
        /* Get all info keys */
        char **keys;
        size_t len = part_get_info_keys(json_part, &keys);
        printf("Number of fields: %u \n", len);

        for( size_t i = 0; i < len; i++) {
            printf("Info Field[%u]: %s\n",i, keys[i]);
        }
        free_string_vec(&keys, len);
    }
    else {
        printf("Was not able to parse json\n");
        return false;
    }

    free_part(json_part);
    return true;
}

/* Create data cache */
int main(void) {
	ConfigFfi cfg = {
		.https = false,
		.base_url = "localhost",
		.port = 8118,
		.version = "v1"
	};

    if (!test_json_parsing()){
        printf("Json Test parsing failed\n");
        return -1;
    }

    DataCache **dc = new_cache( &cfg, 1, 1, 1, 1);
    Part **reference_part = mock_part();
    char *ptype = "opamp";

    /* Add part to cache */
	uint64_t new_ipn = cache_add_part( dc, ptype, reference_part );
    if ( !new_ipn ){
        printf("Was not able to add part to cache\n");
        return -1;
    }

    /* Get part from cache */

    Part **dut = cache_get_part(dc, ptype, new_ipn);
    if( dut == NULL ){
        printf("Could not get part from cache\n");
        return -1;
    }

    char** mpn = part_get_mpn(dut);
    printf("DUT mpn: %s\n", *mpn);

    free_part(reference_part);
    free_part(dut);
    free_cache(dc);

    return 0;
}
