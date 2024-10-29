#include <stdio.h>
#include <stdlib.h>
#include <stdbool.h>
#include <stdint.h>
#include <wc-api.h>

int main(void) {
    
    uint64_t q = 123;
    uint64_t status = 1;
    char* mpn = "OP07BRZ";
    char* mfg = "Analog Devices";
    char* ptype = "opamp";

    Part** part = malloc(sizeof(Part*));
    part = new_part(q, status, mpn, mfg, ptype);

    char** json = malloc( sizeof(char*) );
    size_t json_len = part_to_json( part, json );

    printf("Json size: %lu\nJson data: %s\n", json_len, *json);

    free_part( part );
    //free(*json);
    //free_string(json);
    return 0;   
}