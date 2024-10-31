#include <stdio.h>
#include <stdlib.h>
#include <stdbool.h>
#include <stdint.h>
#include <string.h>
#include <wc-api.h>

int main(void) {
    
    uint64_t q = 123;
    uint64_t status = 1;
    char* mpn = "OP07BRZ";
    char* mfg = "Analog Devices";
    char* ptype = "opamp";

    Part** part = malloc(sizeof(Part*));
    part = new_part(q, status, mpn, mfg, ptype);

    if( !part_add_info( part, "GBP", "600 kHz" ) ){
        printf("Failed to add info field 1\n");
        return -1;
    }
    if( !part_add_info( part, "Input Bias Current", "1.8 nA" ) ){
        printf("Failed to add info field 2\n");
        return -1;
    }
    if( !part_add_info( part, "Input Voltage Offset", "60 µV" ) ){
        printf("Failed to add info field 3\n");
    }
    if( !part_add_info( part, "Package", "8-SOIC" ) ){
        printf("Failed to add info field\n");
    }

    /* Add inventory location */
    if( !part_dist_new( part, "DigiKey", "296-14626-6-ND")){
        printf("Failed to create digikey distributor in part\n");
        return -1;
    }

    if( !part_dist_add_pb(part, "DigiKey", 0.38, 1)){
        printf("Failed to add price break 1 to digikey distributor\n");
        return -1;
    }

    if( !part_dist_add_pb(part, "DigiKey", 0.263, 10)){
        printf("Failed to add price break 10 to digikey distributor\n");
        return -1;
    }

    if( !part_dist_add_pb(part, "DigiKey", 0.2344, 25)){
        printf("Failed to add price break 25 to digikey distributor\n");
        return -1;
    }

    if( !part_dist_add_pb(part, "DigiKey", 0.2024, 100)){
        printf("Failed to add price break 100 to digikey distributor\n");
        return -1;
    }

    if( !part_dist_add_pb(part, "DigiKey", 0.18724, 250)){
        printf("Failed to add price break 250 to digikey distributor\n");
        return -1;
    }

    if( !part_dist_add_pb(part, "DigiKey", 0.17806, 500)){
        printf("Failed to add price break 500 to digikey distributor\n");
        return -1;
    }

    if( !part_dist_add_pb(part, "DigiKey", 0.17051, 1000)){
        printf("Failed to add price break 1000 to digikey distributor\n");
        return -1;
    }

    if( !part_add_inv(part, 1, q)){
        printf("Failed to add inventory location\n");
        return -1;
    }

    char** json = malloc( sizeof(char*) );
    size_t json_len = part_to_json( part, json );

    printf("Json size: %lu\nJson data: %s\n", json_len, *json);

    Part** json_part = part_from_json(json);

    free_part( part );

    if( json_part != NULL && *json_part != NULL){
		
        /* Get an info field data point */
        char** info = malloc( sizeof( char* ));
		info = part_get_info_val( json_part, "GBP");
		if( info != NULL ){
        	printf("GBP: %s\n", *info);
		}
		free_string( info );
    }
    else {
        printf("Was not able to parse json\n");
    }


    free_string(json);
    free_part(json_part);


    return 0;   
}
