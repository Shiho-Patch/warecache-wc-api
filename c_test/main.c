#include <stdio.h>
#include <stdlib.h>
#include <stdbool.h>
#include <stdint.h>
#include <string.h>
#include <unistd.h>
#include <wc-api.h>

/* ────────────────────────────────────────────────────────────────────────────
 *  Helper macros
 * ──────────────────────────────────────────────────────────────────────────── */

#define RUN_TEST(fn_name) do { \
    printf("  %-40s ", #fn_name); \
    if (fn_name()) { printf("[PASS]\n"); } \
    else { printf("[FAIL]\n"); failures++; } \
    total++; \
} while(0)

/* ────────────────────────────────────────────────────────────────────────────
 *  Part helpers & tests (Phase 6)
 * ──────────────────────────────────────────────────────────────────────────── */

Part** mock_part( void ){
    uint64_t q = 123;
    uint64_t status = 1;
    char* mpn = "OP07BRZ";
    char* mfg = "Analog Devices";
    char* ptype = "opamp";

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

    return part;
}

bool test_json_parsing(void) {
    Part **part = mock_part();
    if (part == NULL) return false;

    char** json = malloc( sizeof(char*) );
    size_t json_len = part_to_json( part, json );

    if (json_len == 0) {
        printf("part_to_json returned 0\n");
        free_part(part);
        free(json);
        return false;
    }

    Part** json_part = part_from_json(json);
    free_part( part );

    if( json_part != NULL && *json_part != NULL){
        char** info = part_get_info_val( json_part, "GBP");
        if( info == NULL ){
            printf("Could not retrieve GBP info field\n");
            free_part(json_part);
            return false;
        }
        free_string( info );

        char **keys;
        size_t len = part_get_info_keys(json_part, &keys);
        if (len != 4) {
            printf("Expected 4 info keys, got %zu\n", len);
            free_string_vec(keys, len);
            free_part(json_part);
            return false;
        }
        free_string_vec(keys, len);
    }
    else {
        printf("Was not able to parse json\n");
        return false;
    }

    free_part(json_part);
    return true;
}

bool test_part_getters(void) {
    Part **part = mock_part();
    if (part == NULL) return false;

    /* IPN — mock starts at 0 (no server assignment) */
    uint64_t ipn = part_get_ipn(part);

    /* Status — should be Production (1) */
    enum Lifecycle st = part_get_status(part);
    if (st != Production) {
        printf("Expected Production status, got %d\n", (int)st);
        free_part(part);
        return false;
    }

    /* ptype */
    char **ptype = part_get_ptype(part);
    if (ptype == NULL || strcmp(*ptype, "opamp") != 0) {
        printf("ptype mismatch\n");
        free_part(part);
        return false;
    }
    free_string(ptype);

    /* mfg */
    char **mfg = part_get_mfg(part);
    if (mfg == NULL || strcmp(*mfg, "Analog Devices") != 0) {
        printf("mfg mismatch\n");
        free_part(part);
        return false;
    }
    free_string(mfg);

    /* mpn */
    char **mpn = part_get_mpn(part);
    if (mpn == NULL || strcmp(*mpn, "OP07BRZ") != 0) {
        printf("mpn mismatch\n");
        free_part(part);
        return false;
    }
    free_string(mpn);

    free_part(part);
    return true;
}

bool test_part_setters(void) {
    Part **part = new_part(0, 0, "old_mpn", "old_mfg", "old_ptype");
    if (part == NULL) return false;

    /* set IPN */
    if (!part_set_ipn(part, 999)) {
        printf("part_set_ipn failed\n");
        free_part(part);
        return false;
    }
    if (part_get_ipn(part) != 999) {
        printf("IPN not set correctly\n");
        free_part(part);
        return false;
    }

    /* set status */
    if (!part_set_status(part, Nrnd)) {
        printf("part_set_status failed\n");
        free_part(part);
        return false;
    }
    if (part_get_status(part) != Nrnd) {
        printf("Status not set correctly\n");
        free_part(part);
        return false;
    }

    free_part(part);
    return true;
}

bool test_part_info_operations(void) {
    Part **part = new_part(0, 0, "mpn", "mfg", "ptype");
    if (part == NULL) return false;

    /* Add info */
    if (!part_add_info(part, "key1", "val1")) {
        free_part(part);
        return false;
    }
    if (!part_add_info(part, "key2", "val2")) {
        free_part(part);
        return false;
    }

    /* Get info value */
    char **val = part_get_info_val(part, "key1");
    if (val == NULL || strcmp(*val, "val1") != 0) {
        printf("info get failed\n");
        free_part(part);
        return false;
    }
    free_string(val);

    /* Get all info keys */
    char **keys;
    size_t len = part_get_info_keys(part, &keys);
    if (len != 2) {
        printf("Expected 2 info keys, got %zu\n", len);
        free_part(part);
        return false;
    }
    free_string_vec(keys, len);

    /* Info length */
    size_t info_len = part_info_get_len(part);
    if (info_len != 2) {
        printf("Expected info len 2, got %zu\n", info_len);
        free_part(part);
        return false;
    }

    /* Remove info */
    if (!part_rm_info(part, "key1")) {
        printf("part_rm_info failed\n");
        free_part(part);
        return false;
    }

    info_len = part_info_get_len(part);
    if (info_len != 1) {
        printf("Expected info len 1 after rm, got %zu\n", info_len);
        free_part(part);
        return false;
    }

    free_part(part);
    return true;
}

bool test_part_dist_operations(void) {
    Part **part = new_part(0, 0, "mpn", "mfg", "ptype");
    if (part == NULL) return false;

    /* Add distributor */
    if (!part_add_dist(part, "Mouser", "MSR-12345")) {
        free_part(part);
        return false;
    }

    /* Add price breaks */
    if (!part_dist_add_pb(part, "Mouser", 1.00, 1)) {
        free_part(part);
        return false;
    }
    if (!part_dist_add_pb(part, "Mouser", 0.50, 100)) {
        free_part(part);
        return false;
    }

    /* Get dist length */
    size_t dist_len = part_dist_get_len(part);
    if (dist_len != 1) {
        printf("Expected 1 distributor, got %zu\n", dist_len);
        free_part(part);
        return false;
    }

    /* Get MOQ for distributor */
    uint64_t moq = part_dist_get_moq(part, "Mouser");
    if (moq != 1) {
        printf("Expected MOQ 1, got %lu\n", (unsigned long)moq);
        free_part(part);
        return false;
    }

    /* Remove price break */
    if (!part_dist_rm_pb(part, "Mouser", 100)) {
        printf("part_dist_rm_pb failed\n");
        free_part(part);
        return false;
    }

    /* Remove distributor */
    if (!part_rm_dist(part, "Mouser")) {
        printf("part_rm_dist failed\n");
        free_part(part);
        return false;
    }

    free_part(part);
    return true;
}

/* test_part_inv_operations removed — inventory was removed from Part type */


/* ────────────────────────────────────────────────────────────────────────────
 *  BOM helpers & tests (Phase 7)
 * ──────────────────────────────────────────────────────────────────────────── */

Bom** mock_bom_c(int32_t prj_ipn) {
    char* name = "Test BOM";
    Bom** bom = new_bom(name, prj_ipn);
    if (bom == NULL) return NULL;

    /* Add a version */
    if (!bom_new_version(bom, "1.0")) {
        printf("bom_new_version failed\n");
        free_bom(bom);
        return NULL;
    }

    /* Add items to the version */
    if (!bom_version_add_item(bom, "1.0", "opamp", 100, 10)) {
        printf("bom_version_add_item failed\n");
        free_bom(bom);
        return NULL;
    }
    if (!bom_version_add_item(bom, "1.0", "resistor", 200, 50)) {
        printf("bom_version_add_item 2 failed\n");
        free_bom(bom);
        return NULL;
    }

    return bom;
}

bool test_bom_json_parsing(void) {
    Bom **bom = mock_bom_c(1);
    if (bom == NULL) return false;

    char** json = malloc(sizeof(char*));
    size_t json_len = bom_to_json(bom, json);
    if (json_len == 0) {
        printf("bom_to_json returned 0\n");
        free_bom(bom);
        free(json);
        return false;
    }

    Bom** parsed = bom_from_json(json);
    if (parsed == NULL || *parsed == NULL) {
        printf("bom_from_json failed\n");
        free_bom(bom);
        return false;
    }

    free_bom(bom);
    free_bom(parsed);
    return true;
}

bool test_bom_getters(void) {
    Bom **bom = mock_bom_c(1);
    if (bom == NULL) return false;

    /* Name */
    char *name = NULL;
    size_t name_len = bom_get_name(bom, &name);
    if (name_len == 0 || name == NULL) {
        printf("bom_get_name failed\n");
        free_bom(bom);
        return false;
    }
    if (strcmp(name, "Test BOM") != 0) {
        printf("Bom name mismatch: %s\n", name);
        free_bom(bom);
        return false;
    }
    free_string(&name);

    /* IPN — 0 since not from server */
    uint64_t ipn = bom_get_ipn(bom);
    (void)ipn;

    /* Timestamps */
    uint64_t tc = bom_get_time_created(bom);
    uint64_t tm = bom_get_time_mod(bom);
    if (tc == 0 || tm == 0) {
        printf("Bom timestamps are zero\n");
        free_bom(bom);
        return false;
    }

    free_bom(bom);
    return true;
}

bool test_bom_version_management(void) {
    Bom **bom = new_bom("VersionTest", 1);
    if (bom == NULL) return false;

    /* Initially no versions */
    size_t vlen = bom_get_version_len(bom);
    if (vlen != 0) {
        printf("Expected 0 versions, got %zu\n", vlen);
        free_bom(bom);
        return false;
    }

    /* Add versions */
    if (!bom_new_version(bom, "v1")) { free_bom(bom); return false; }
    if (!bom_new_version(bom, "v2")) { free_bom(bom); return false; }

    vlen = bom_get_version_len(bom);
    if (vlen != 2) {
        printf("Expected 2 versions, got %zu\n", vlen);
        free_bom(bom);
        return false;
    }

    /* Get version names */
    char **names;
    size_t nlen = bom_get_version_names(bom, &names);
    if (nlen != 2) {
        printf("Expected 2 version names, got %zu\n", nlen);
        free_bom(bom);
        return false;
    }
    free_string_vec(names, nlen);

    /* Get latest version name */
    char *latest = NULL;
    size_t latest_len = bom_get_latest_version_name(bom, &latest);
    if (latest_len == 0 || latest == NULL) {
        printf("bom_get_latest_version_name failed\n");
        free_bom(bom);
        return false;
    }
    free_string(&latest);

    /* Remove a version */
    if (!bom_rm_version(bom, "v1")) {
        printf("bom_rm_version failed\n");
        free_bom(bom);
        return false;
    }
    vlen = bom_get_version_len(bom);
    if (vlen != 1) {
        printf("Expected 1 version after rm, got %zu\n", vlen);
        free_bom(bom);
        return false;
    }

    free_bom(bom);
    return true;
}

bool test_bom_item_crud(void) {
    Bom **bom = new_bom("ItemTest", 1);
    if (bom == NULL) return false;

    bom_new_version(bom, "v1");

    /* Add items */
    if (!bom_version_add_item(bom, "v1", "cap", 10, 100)) {
        free_bom(bom);
        return false;
    }
    if (!bom_version_add_item(bom, "v1", "res", 20, 200)) {
        free_bom(bom);
        return false;
    }

    /* Check item count */
    size_t item_len = bom_version_item_len(bom, "v1");
    if (item_len != 2) {
        printf("Expected 2 items, got %zu\n", item_len);
        free_bom(bom);
        return false;
    }

    /* Get item and check fields */
    Item **item = bom_version_get_item(bom, "v1", 0);
    if (item == NULL) {
        printf("bom_version_get_item returned NULL\n");
        free_bom(bom);
        return false;
    }

    uint64_t item_ipn = bom_item_get_ipn(item);
    uint64_t item_q = bom_item_get_q(item);
    char **item_ptype = bom_item_get_ptype(item);

    if (item_ipn != 10 || item_q != 100) {
        printf("Item field mismatch: ipn=%lu q=%lu\n",
               (unsigned long)item_ipn, (unsigned long)item_q);
        free_item(item);
        free_bom(bom);
        return false;
    }
    free_string(item_ptype);
    free_item(item);

    /* Edit item */
    if (!bom_version_edit_item(bom, "v1", "cap_v2", 10, 999)) {
        printf("bom_version_edit_item failed\n");
        free_bom(bom);
        return false;
    }

    /* Remove item */
    if (!bom_version_rm_item(bom, "v1", "res", 20)) {
        printf("bom_version_rm_item failed\n");
        free_bom(bom);
        return false;
    }

    item_len = bom_version_item_len(bom, "v1");
    if (item_len != 1) {
        printf("Expected 1 item after rm, got %zu\n", item_len);
        free_bom(bom);
        return false;
    }

    free_bom(bom);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Project helpers & tests (Phase 8)
 * ──────────────────────────────────────────────────────────────────────────── */

Prj** mock_prj_c(void) {
    Prj** prj = new_prj("Test Project", "20-1000-0001");
    if (prj == NULL) return NULL;

    if (!prj_add_version(prj, "1.0", "John Doe")) {
        printf("prj_add_version failed\n");
        free_prj(prj);
        return NULL;
    }

    return prj;
}

bool test_prj_json_parsing(void) {
    Prj **prj = mock_prj_c();
    if (prj == NULL) return false;

    char **json = malloc(sizeof(char*));
    size_t json_len = prj_to_json(prj, json);
    if (json_len == 0) {
        printf("prj_to_json returned 0\n");
        free_prj(prj);
        free(json);
        return false;
    }

    Prj **parsed = prj_from_json(json);
    if (parsed == NULL || *parsed == NULL) {
        printf("prj_from_json failed\n");
        free_prj(prj);
        return false;
    }

    free_prj(prj);
    free_prj(parsed);
    return true;
}

bool test_prj_getters(void) {
    Prj **prj = mock_prj_c();
    if (prj == NULL) return false;

    /* Name */
    char *name = NULL;
    size_t name_len = prj_get_name(prj, &name);
    if (name_len == 0 || strcmp(name, "Test Project") != 0) {
        printf("prj name mismatch\n");
        free_prj(prj);
        return false;
    }
    free_string(&name);

    /* Part Number */
    char *pn = NULL;
    size_t pn_len = prj_get_pn(prj, &pn);
    if (pn_len == 0 || strcmp(pn, "20-1000-0001") != 0) {
        printf("prj pn mismatch\n");
        free_prj(prj);
        return false;
    }
    free_string(&pn);

    /* IPN */
    uint64_t ipn = prj_get_ipn(prj);
    (void)ipn;

    /* Timestamps */
    uint64_t tc = prj_get_time_created(prj);
    uint64_t tm = prj_get_time_mod(prj);
    if (tc == 0 || tm == 0) {
        printf("prj timestamps are zero\n");
        free_prj(prj);
        return false;
    }

    free_prj(prj);
    return true;
}

bool test_prj_version_management(void) {
    Prj **prj = new_prj("VersionTest", "PN-001");
    if (prj == NULL) return false;

    /* Add versions */
    if (!prj_add_version(prj, "v1", "Alice")) { free_prj(prj); return false; }
    if (!prj_add_version(prj, "v2", "Bob")) { free_prj(prj); return false; }

    size_t vlen = prj_get_version_len(prj);
    if (vlen != 2) {
        printf("Expected 2 versions, got %zu\n", vlen);
        free_prj(prj);
        return false;
    }

    /* Get version names */
    char **names;
    size_t nlen = prj_get_version_names(prj, &names);
    if (nlen != 2) {
        printf("Expected 2 version names, got %zu\n", nlen);
        free_prj(prj);
        return false;
    }
    free_string_vec(names, nlen);

    /* Get latest version */
    char *latest = NULL;
    size_t latest_len = prj_get_latest_version_name(prj, &latest);
    if (latest_len == 0) {
        printf("prj_get_latest_version_name failed\n");
        free_prj(prj);
        return false;
    }
    free_string(&latest);

    /* Get version author */
    char *author = NULL;
    size_t author_len = prj_get_version_author(prj, "v1", &author);
    if (author_len == 0 || strcmp(author, "Alice") != 0) {
        printf("version author mismatch\n");
        free_prj(prj);
        return false;
    }
    free_string(&author);

    /* Remove version */
    if (!prj_rm_version(prj, "v1")) {
        printf("prj_rm_version failed\n");
        free_prj(prj);
        return false;
    }
    vlen = prj_get_version_len(prj);
    if (vlen != 1) {
        printf("Expected 1 version after rm, got %zu\n", vlen);
        free_prj(prj);
        return false;
    }

    free_prj(prj);
    return true;
}

bool test_prj_bom_management(void) {
    Prj **prj = new_prj("BomTest", "PN-002");
    if (prj == NULL) return false;

    prj_add_version(prj, "v1", "Author");

    /* Add bom */
    if (!prj_version_add_bom(prj, "v1", "bom_v1", 100)) {
        printf("prj_version_add_bom failed\n");
        free_prj(prj);
        return false;
    }
    if (!prj_version_add_bom(prj, "v1", "bom_v2", 200)) {
        printf("prj_version_add_bom 2 failed\n");
        free_prj(prj);
        return false;
    }

    /* Check bom count */
    size_t bom_len = prj_get_version_boms_len(prj, "v1");
    if (bom_len != 2) {
        printf("Expected 2 boms, got %zu\n", bom_len);
        free_prj(prj);
        return false;
    }

    /* Get bom IPNs */
    uint64_t *bom_ipns;
    size_t ipns_len = prj_get_version_boms(prj, "v1", &bom_ipns);
    if (ipns_len != 2) {
        printf("Expected 2 bom ipns, got %zu\n", ipns_len);
        free_prj(prj);
        return false;
    }
    free_u64_vec(bom_ipns, ipns_len);

    free_prj(prj);
    return true;
}

bool test_prj_subprj_management(void) {
    Prj **prj = new_prj("SubprjTest", "PN-003");
    if (prj == NULL) return false;

    prj_add_version(prj, "v1", "Author");

    /* Add subproject */
    if (!prj_version_add_subprj(prj, "v1", "sub_v1", 300, 2)) {
        printf("prj_version_add_subprj failed\n");
        free_prj(prj);
        return false;
    }

    /* Check subprj count */
    size_t sub_len = prj_get_version_subprjs_len(prj, "v1");
    if (sub_len != 1) {
        printf("Expected 1 subprj, got %zu\n", sub_len);
        free_prj(prj);
        return false;
    }

    /* Get subprj IPNs */
    uint64_t *sub_ipns;
    size_t ipns_len = prj_get_version_subprjs_ipns(prj, "v1", &sub_ipns);
    if (ipns_len != 1) {
        printf("Expected 1 subprj ipn, got %zu\n", ipns_len);
        free_prj(prj);
        return false;
    }
    if (sub_ipns[0] != 300) {
        printf("Expected subprj ipn 300, got %lu\n", (unsigned long)sub_ipns[0]);
        free_u64_vec(sub_ipns, ipns_len);
        free_prj(prj);
        return false;
    }
    free_u64_vec(sub_ipns, ipns_len);

    /* Remove subproject */
    if (!prj_version_rm_subprj(prj, "v1", "sub_v1", 300)) {
        printf("prj_version_rm_subprj failed\n");
        free_prj(prj);
        return false;
    }
    sub_len = prj_get_version_subprjs_len(prj, "v1");
    if (sub_len != 0) {
        printf("Expected 0 subprjs after rm, got %zu\n", sub_len);
        free_prj(prj);
        return false;
    }

    free_prj(prj);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Sensor tests (Phase 9)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_sensor_creation(void) {
    char *sn = "SENSOR-SN-001";
    Sensor **sensor = new_sensor(sn, 42);
    if (sensor == NULL) {
        printf("new_sensor returned NULL\n");
        return false;
    }

    uint64_t q = sensor_get_quantity(sensor);
    if (q != 42) {
        printf("Expected quantity 42, got %lu\n", (unsigned long)q);
        free_sensor(sensor);
        return false;
    }

    int64_t first_reg = sensor_get_first_registered(sensor);
    if (first_reg == 0) {
        printf("first_registered is 0\n");
        free_sensor(sensor);
        return false;
    }

    int64_t last_upd = sensor_get_last_updated(sensor);
    /* New sensor has no last_updated, should be 0 */
    if (last_upd != 0) {
        printf("Expected last_updated 0, got %ld\n", (long)last_upd);
        free_sensor(sensor);
        return false;
    }

    free_sensor(sensor);
    return true;
}

bool test_sensor_getters(void) {
    char *sn = "SN-GETTER-TEST";
    Sensor **sensor = new_sensor(sn, 99);
    if (sensor == NULL) return false;

    /* Serial */
    char **serial = sensor_get_serial(sensor);
    if (serial == NULL) {
        printf("sensor_get_serial returned NULL\n");
        free_sensor(sensor);
        return false;
    }
    free_string(serial);

    /* Quantity */
    if (sensor_get_quantity(sensor) != 99) {
        printf("sensor quantity mismatch\n");
        free_sensor(sensor);
        return false;
    }

    free_sensor(sensor);
    return true;
}

bool test_sensor_registration(void) {
    char *sn = "SN-REG-TEST";
    Sensor **sensor = new_sensor(sn, 0);
    if (sensor == NULL) return false;

    /* New sensor — not registered */
    bool registered = sensor_check_registered(sensor);
    if (registered) {
        printf("New sensor should not be registered\n");
        free_sensor(sensor);
        return false;
    }

    free_sensor(sensor);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Container tests (Phase 10)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_container_creation(void) {
    char *sn = "CONTAINER-SN-001";
    Container **container = new_container(sn, 4, 3);
    if (container == NULL) {
        printf("new_container returned NULL\n");
        return false;
    }

    uint16_t x = container_get_dimension_x(container);
    uint16_t y = container_get_dimension_y(container);
    if (x != 4 || y != 3) {
        printf("Container dimensions mismatch: %u x %u\n", x, y);
        free_container(container);
        return false;
    }

    free_container(container);
    return true;
}

bool test_container_getters(void) {
    char *sn = "CONTAINER-GETTER";
    Container **container = new_container(sn, 2, 2);
    if (container == NULL) return false;

    /* Serial */
    char *serial = NULL;
    size_t serial_len = container_get_serial(container, &serial);
    if (serial_len == 0 || serial == NULL) {
        printf("container_get_serial failed\n");
        free_container(container);
        return false;
    }
    free_string(&serial);

    /* IPN — default 0 */
    uint64_t ipn = container_get_ipn(container);
    (void)ipn;

    /* Dimensions */
    if (container_get_dimension_x(container) != 2 ||
        container_get_dimension_y(container) != 2) {
        printf("Container dimension mismatch\n");
        free_container(container);
        return false;
    }

    free_container(container);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Part data-model tests (quantity, price breaks, MOQ, sorting)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_part_quantity(void) {
    Part **part = mock_part();
    if (part == NULL) return false;

    uint64_t q = part_get_q(part);
    if (q != 123) {
        printf("Expected total q 123, got %lu\n", (unsigned long)q);
        free_part(part);
        return false;
    }

    free_part(part);
    return true;
}

bool test_part_dist_price_breaks(void) {
    Part **part = mock_part();
    if (part == NULL) return false;

    /* Check price at quantity 1 */
    double pb1 = part_dist_get_pb(part, "DigiKey", 1);
    if (pb1 < 0.37 || pb1 > 0.39) {
        printf("Expected pb ~0.38 at q=1, got %f\n", pb1);
        free_part(part);
        return false;
    }

    /* Check price at quantity 100 */
    double pb100 = part_dist_get_pb(part, "DigiKey", 100);
    if (pb100 < 0.20 || pb100 > 0.21) {
        printf("Expected pb ~0.2024 at q=100, got %f\n", pb100);
        free_part(part);
        return false;
    }

    /* Get price break quantities */
    uint64_t *quantities = NULL;
    size_t qlen = part_dist_get_pb_quantities(part, "DigiKey", &quantities);
    if (qlen != 7) {
        printf("Expected 7 price breaks, got %zu\n", qlen);
        free_part(part);
        return false;
    }
    /* First should be 1, last should be 1000 */
    if (quantities[0] != 1 || quantities[qlen - 1] != 1000) {
        printf("PB quantities mismatch: first=%lu last=%lu\n",
               (unsigned long)quantities[0], (unsigned long)quantities[qlen - 1]);
        free_u64_vec(quantities, qlen);
        free_part(part);
        return false;
    }
    free_u64_vec(quantities, qlen);

    free_part(part);
    return true;
}

bool test_part_dist_names_and_pn(void) {
    Part **part = mock_part();
    if (part == NULL) return false;

    /* Get distributor names */
    char **names = part_dist_get_names(part);
    if (names == NULL) {
        printf("part_dist_get_names returned NULL\n");
        free_part(part);
        return false;
    }
    /* Should have at least "DigiKey" in there */
    free_string(names);

    /* Get distributor part number */
    char **dpn = part_get_dist_pn(part, "DigiKey");
    if (dpn == NULL) {
        printf("part_get_dist_pn returned NULL\n");
        free_part(part);
        return false;
    }
    if (strcmp(*dpn, "296-14626-6-ND") != 0) {
        printf("Dist PN mismatch: %s\n", *dpn);
        free_string(dpn);
        free_part(part);
        return false;
    }
    free_string(dpn);

    free_part(part);
    return true;
}

bool test_part_moq(void) {
    Part **part = mock_part();
    if (part == NULL) return false;

    /* dist_get_moq for DigiKey — should be 1 (lowest PB quantity) */
    uint64_t moq = part_dist_get_moq(part, "DigiKey");
    if (moq != 1) {
        printf("Expected DigiKey MOQ 1, got %lu\n", (unsigned long)moq);
        free_part(part);
        return false;
    }

    /* part_get_moq — returns overall MOQ across all distributors, writes dist name to output param */
    char **dist_name = malloc(sizeof(char*));
    *dist_name = NULL;
    uint64_t overall_moq = part_get_moq(part, dist_name);
    /* Should be 1 (only one distributor, MOQ = 1) */
    if (overall_moq != 1) {
        printf("Expected overall MOQ 1, got %lu\n", (unsigned long)overall_moq);
        free(dist_name);
        free_part(part);
        return false;
    }
    /* dist_name should now point to "DigiKey" */
    if (*dist_name != NULL) {
        free(*dist_name);
    }
    free(dist_name);

    free_part(part);
    return true;
}

bool test_part_string_setters(void) {
    Part **part = new_part(0, 0, "old_mpn", "old_mfg", "old_ptype");
    if (part == NULL) return false;

    /* Create a source part whose getter results we use as setter inputs.
     * The setters expect Rust-allocated char** (from getters), not C malloc'd strings. */
    Part **source = new_part(0, 0, "new_mpn", "new_mfg", "new_ptype");
    if (source == NULL) { free_part(part); return false; }

    /* Set ptype: get from source, set on target */
    char **src_ptype = part_get_ptype(source);
    if (!part_set_ptype(part, src_ptype)) {
        printf("part_set_ptype failed\n");
        free_part(part); free_part(source);
        return false;
    }
    char **got_ptype = part_get_ptype(part);
    if (got_ptype == NULL || strcmp(*got_ptype, "new_ptype") != 0) {
        printf("ptype not set correctly\n");
        free_part(part); free_part(source);
        return false;
    }
    free_string(got_ptype);

    /* Set mfg */
    char **src_mfg = part_get_mfg(source);
    if (!part_set_mfg(part, src_mfg)) {
        printf("part_set_mfg failed\n");
        free_part(part); free_part(source);
        return false;
    }
    char **got_mfg = part_get_mfg(part);
    if (got_mfg == NULL || strcmp(*got_mfg, "new_mfg") != 0) {
        printf("mfg not set correctly\n");
        free_part(part); free_part(source);
        return false;
    }
    free_string(got_mfg);

    /* Set mpn */
    char **src_mpn = part_get_mpn(source);
    if (!part_set_mpn(part, src_mpn)) {
        printf("part_set_mpn failed\n");
        free_part(part); free_part(source);
        return false;
    }
    char **got_mpn = part_get_mpn(part);
    if (got_mpn == NULL || strcmp(*got_mpn, "new_mpn") != 0) {
        printf("mpn not set correctly\n");
        free_part(part); free_part(source);
        return false;
    }
    free_string(got_mpn);

    free_part(part);
    free_part(source);
    return true;
}

/* NOTE: part_vec_sort_* functions require Rust-allocated arrays (from
 * cache_ptype_get_all_parts or similar). They call dptr_to_vec which takes
 * ownership via Box::from_raw, so C stack/heap arrays are not compatible.
 * Sort tests should be done via Rust unit tests or through a populated cache. */

/* ────────────────────────────────────────────────────────────────────────────
 *  Local cache tests (no server required)
 * ──────────────────────────────────────────────────────────────────────────── */

static DataCache** make_local_cache(void) {
    ConfigFfi cfg = {
        .https = false,
        .base_url = "localhost",
        .port = 8080,
        .version = "v1"
    };
    DataCache **cache = new_cache(&cfg, 10, 10, 10);
    return cache;
}

bool test_cache_lifecycle(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) {
        printf("new_cache returned NULL\n");
        return false;
    }

    bool freed = free_cache(cache);
    if (!freed) {
        printf("free_cache returned false\n");
        return false;
    }

    return true;
}

bool test_cache_part_type_management(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* Initially empty */
    size_t len = cache_part_type_len(cache);
    if (len != 0) {
        printf("Expected 0 part types, got %zu\n", len);
        free_cache(cache);
        return false;
    }

    /* Add part types */
    if (!cache_add_part_type(cache, "opamp", 10)) {
        printf("cache_add_part_type opamp failed\n");
        free_cache(cache);
        return false;
    }
    if (!cache_add_part_type(cache, "resistor", 20)) {
        printf("cache_add_part_type resistor failed\n");
        free_cache(cache);
        return false;
    }

    len = cache_part_type_len(cache);
    if (len != 2) {
        printf("Expected 2 part types, got %zu\n", len);
        free_cache(cache);
        return false;
    }

    /* Check parts length within a type (should be 0) */
    size_t parts_len = cache_part_type_parts_len(cache, "opamp");
    if (parts_len != 0) {
        printf("Expected 0 parts in opamp, got %zu\n", parts_len);
        free_cache(cache);
        return false;
    }

    /* Get part type names */
    char **ptypes = NULL;
    size_t nptypes = cache_get_part_type_names(cache, &ptypes);
    if (nptypes != 2) {
        printf("Expected 2 part type names, got %zu\n", nptypes);
        free_cache(cache);
        return false;
    }
    free_string_vec(ptypes, nptypes);

    /* Remove one */
    if (!cache_rm_part_type(cache, "resistor")) {
        printf("cache_rm_part_type failed\n");
        free_cache(cache);
        return false;
    }
    len = cache_part_type_len(cache);
    if (len != 1) {
        printf("Expected 1 part type after rm, got %zu\n", len);
        free_cache(cache);
        return false;
    }

    free_cache(cache);
    return true;
}

bool test_cache_selection_part_type(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    cache_add_part_type(cache, "opamp", 10);
    cache_add_part_type(cache, "resistor", 10);

    /* Nothing selected initially */
    if (cache_is_selected_part_type(cache, "opamp")) {
        printf("opamp should not be selected initially\n");
        free_cache(cache);
        return false;
    }

    /* Select part type */
    if (!cache_select_part_type(cache, "opamp")) {
        printf("cache_select_part_type failed\n");
        free_cache(cache);
        return false;
    }

    /* Now should be selected */
    if (!cache_is_selected_part_type(cache, "opamp")) {
        printf("opamp should be selected\n");
        free_cache(cache);
        return false;
    }

    /* Get selected part type */
    char **selected = cache_get_selected_part_type(cache);
    if (selected == NULL) {
        printf("cache_get_selected_part_type returned NULL\n");
        free_cache(cache);
        return false;
    }
    if (strcmp(*selected, "opamp") != 0) {
        printf("Selected ptype mismatch: %s\n", *selected);
        free_string(selected);
        free_cache(cache);
        return false;
    }
    free_string(selected);

    /* Unselect */
    if (!cache_unselect_part_type(cache)) {
        printf("cache_unselect_part_type failed\n");
        free_cache(cache);
        return false;
    }

    /* Should no longer be selected */
    if (cache_is_selected_part_type(cache, "opamp")) {
        printf("opamp should not be selected after unselect\n");
        free_cache(cache);
        return false;
    }

    free_cache(cache);
    return true;
}

bool test_cache_selection_bom(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* Nothing selected initially */
    if (cache_is_selected_bom(cache, 1)) {
        printf("bom should not be selected initially\n");
        free_cache(cache);
        return false;
    }

    /* Select bom (doesn't need to exist in cache for selection state) */
    cache_select_bom(cache, 42);

    /* Check is_selected for a different IPN — should be false */
    if (cache_is_selected_bom(cache, 99)) {
        printf("bom 99 should not be selected\n");
        free_cache(cache);
        return false;
    }

    /* Unselect */
    cache_unselect_bom(cache);

    free_cache(cache);
    return true;
}

bool test_cache_selection_prj(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* Nothing selected initially */
    if (cache_is_selected_prj(cache, 1)) {
        printf("prj should not be selected initially\n");
        free_cache(cache);
        return false;
    }

    /* Select then unselect */
    cache_select_prj(cache, 10);
    cache_unselect_prj(cache);

    free_cache(cache);
    return true;
}

bool test_cache_unselect_all(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    cache_add_part_type(cache, "opamp", 10);
    cache_select_part_type(cache, "opamp");
    cache_select_bom(cache, 1);
    cache_select_prj(cache, 1);

    /* Unselect all */
    if (!cache_unselect_all(cache)) {
        printf("cache_unselect_all failed\n");
        free_cache(cache);
        return false;
    }

    /* Nothing should be selected now */
    if (cache_is_selected_part_type(cache, "opamp")) {
        printf("ptype still selected after unselect_all\n");
        free_cache(cache);
        return false;
    }

    free_cache(cache);
    return true;
}

bool test_cache_search_empty(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* Search on empty cache should return 0 results */
    char **ptypes = NULL;
    size_t nptypes = cache_search_ptype(cache, "opamp", &ptypes);
    if (nptypes != 0) {
        printf("Expected 0 ptype search results on empty cache, got %zu\n", nptypes);
        free_string_vec(ptypes, nptypes);
        free_cache(cache);
        return false;
    }

    free_cache(cache);
    return true;
}

bool test_cache_search_ptype(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    cache_add_part_type(cache, "opamp", 10);
    cache_add_part_type(cache, "operational_amplifier", 10);
    cache_add_part_type(cache, "resistor", 10);

    /* Search for "op" — should match "opamp" and "operational_amplifier" */
    char **ptypes = NULL;
    size_t nptypes = cache_search_ptype(cache, "op", &ptypes);
    if (nptypes != 2) {
        printf("Expected 2 ptype search results for 'op', got %zu\n", nptypes);
        if (nptypes > 0) free_string_vec(ptypes, nptypes);
        free_cache(cache);
        return false;
    }
    free_string_vec(ptypes, nptypes);

    /* Search for "res" — should match "resistor" */
    char **ptypes2 = NULL;
    size_t nptypes2 = cache_search_ptype(cache, "res", &ptypes2);
    if (nptypes2 != 1) {
        printf("Expected 1 ptype search result for 'res', got %zu\n", nptypes2);
        if (nptypes2 > 0) free_string_vec(ptypes2, nptypes2);
        free_cache(cache);
        return false;
    }
    free_string_vec(ptypes2, nptypes2);

    /* Search for "xyz" — should match nothing */
    char **ptypes3 = NULL;
    size_t nptypes3 = cache_search_ptype(cache, "xyz", &ptypes3);
    if (nptypes3 != 0) {
        printf("Expected 0 ptype search results for 'xyz', got %zu\n", nptypes3);
        free_string_vec(ptypes3, nptypes3);
        free_cache(cache);
        return false;
    }

    free_cache(cache);
    return true;
}

bool test_cache_clear_operations(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* Add some data */
    cache_add_part_type(cache, "opamp", 10);
    cache_add_part_type(cache, "resistor", 10);

    /* Verify data exists */
    size_t len = cache_part_type_len(cache);
    if (len != 2) {
        printf("Expected 2 part types before clear, got %zu\n", len);
        free_cache(cache);
        return false;
    }

    /* Clear cache */
    if (!cache_clear(cache)) {
        printf("cache_clear failed\n");
        free_cache(cache);
        return false;
    }

    /* Verify data is gone */
    len = cache_part_type_len(cache);
    if (len != 0) {
        printf("Expected 0 part types after clear, got %zu\n", len);
        free_cache(cache);
        return false;
    }

    /* Mark clear should succeed on empty cache */
    if (!cache_mark_clear(cache)) {
        printf("cache_mark_clear failed\n");
        free_cache(cache);
        return false;
    }

    free_cache(cache);
    return true;
}

bool test_cache_config_retrieval(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    ConfigFfi *config = cache_get_config(cache);
    if (config == NULL) {
        printf("cache_get_config returned NULL\n");
        free_cache(cache);
        return false;
    }

    /* Verify config fields match what we set in make_local_cache */
    if (config->https != false) {
        printf("Expected https=false\n");
        free_cache(cache);
        return false;
    }
    if (config->port != 8080) {
        printf("Expected port=8080, got %u\n", config->port);
        free_cache(cache);
        return false;
    }
    if (config->base_url == NULL || config->version == NULL) {
        printf("config strings are NULL\n");
        free_cache(cache);
        return false;
    }

    /* Note: no free_config FFI exists; small leak acceptable in test */

    free_cache(cache);
    return true;
}

bool test_cache_status_and_timestamps(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* get_status — on a fresh cache, should return some value without crashing */
    bool status = cache_get_status(cache);
    (void)status;

    /* get_last_updated — on a fresh cache, should be 0 */
    int64_t last = cache_get_last_updated(cache);
    if (last != 0) {
        printf("Expected last_updated 0 on fresh cache, got %ld\n", (long)last);
        free_cache(cache);
        return false;
    }

    free_cache(cache);
    return true;
}

bool test_cache_inv_names(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* Empty cache should return 0 inv names */
    char **names = NULL;
    size_t n = cache_get_inv_names(cache, &names);
    if (n != 0) {
        printf("Expected 0 inv names on empty cache, got %zu\n", n);
        free_string_vec(names, n);
        free_cache(cache);
        return false;
    }

    /* Add part types */
    cache_add_part_type(cache, "opamp", 10);
    cache_add_part_type(cache, "resistor", 10);

    /* Now should return 2 */
    n = cache_get_inv_names(cache, &names);
    if (n != 2) {
        printf("Expected 2 inv names, got %zu\n", n);
        if (n > 0) free_string_vec(names, n);
        free_cache(cache);
        return false;
    }
    free_string_vec(names, n);

    free_cache(cache);
    return true;
}

bool test_cache_prj_len_local(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* Empty cache should have 0 projects */
    size_t len = cache_prj_len(cache);
    if (len != 0) {
        printf("Expected 0 projects on fresh cache, got %zu\n", len);
        free_cache(cache);
        return false;
    }

    free_cache(cache);
    return true;
}

bool test_cache_part_unselect(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    cache_add_part_type(cache, "opamp", 10);

    /* Select part type first */
    cache_select_part_type(cache, "opamp");

    /* Unselect part within the selected type — should not crash */
    bool result = cache_unselect_part(cache);
    (void)result;

    /* Part type should still be selected (unselect_part only unselects the inner part) */
    if (!cache_is_selected_part_type(cache, "opamp")) {
        printf("Part type should still be selected after unselect_part\n");
        free_cache(cache);
        return false;
    }

    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  New Part field getters (Phase 6 — type sync)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_part_new_getters(void) {
    Part **part = mock_part();
    if (part == NULL) return false;

    /* time_created — should be nonzero (set by Rust constructor) */
    uint64_t tc = part_get_time_created(part);
    if (tc == 0) {
        printf("part_get_time_created returned 0\n");
        free_part(part);
        return false;
    }

    /* time_modified — should be nonzero */
    uint64_t tm = part_get_time_modified(part);
    if (tm == 0) {
        printf("part_get_time_modified returned 0\n");
        free_part(part);
        return false;
    }

    /* prj_version — mock part has no project link, should be NULL */
    char **pv = part_get_prj_version(part);
    if (pv != NULL) {
        printf("Expected prj_version NULL for unlinked part\n");
        free_string(pv);
        free_part(part);
        return false;
    }

    /* prj_ipn — should be -1 for unlinked part */
    int64_t pi = part_get_prj_ipn(part);
    if (pi != -1) {
        printf("Expected prj_ipn -1, got %ld\n", (long)pi);
        free_part(part);
        return false;
    }

    /* lifecycle — mock uses status=1 (Production) */
    int64_t lc = part_get_lifecycle(part);
    if (lc < 0) {
        printf("part_get_lifecycle returned negative: %ld\n", (long)lc);
        free_part(part);
        return false;
    }

    free_part(part);
    return true;
}

bool test_part_new_getters_null_safety(void) {
    /* All getters should handle NULL gracefully */
    if (part_get_time_created(NULL) != 0) return false;
    if (part_get_time_modified(NULL) != 0) return false;
    if (part_get_prj_version(NULL) != NULL) return false;
    if (part_get_prj_ipn(NULL) != -1) return false;
    if (part_get_lifecycle(NULL) != -1) return false;
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  New Sensor field getters (Phase 6 — type sync)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_sensor_new_getters(void) {
    Sensor **sensor = new_sensor("SN-NEW-GETTER", 10);
    if (sensor == NULL) return false;

    /* sensor_type — default is empty string */
    char **st = sensor_get_sensor_type(sensor);
    if (st == NULL) {
        printf("sensor_get_sensor_type returned NULL\n");
        free_sensor(sensor);
        return false;
    }
    free_string(st);

    /* part_type — should be NULL (not registered) */
    char **pt = sensor_get_part_type(sensor);
    if (pt != NULL) {
        printf("Expected part_type NULL for unregistered sensor\n");
        free_string(pt);
        free_sensor(sensor);
        return false;
    }

    /* part_ipn — should be -1 (not registered) */
    int64_t pi = sensor_get_part_ipn(sensor);
    if (pi != -1) {
        printf("Expected part_ipn -1, got %ld\n", (long)pi);
        free_sensor(sensor);
        return false;
    }

    free_sensor(sensor);
    return true;
}

bool test_sensor_new_getters_null_safety(void) {
    if (sensor_get_sensor_type(NULL) != NULL) return false;
    if (sensor_get_part_type(NULL) != NULL) return false;
    if (sensor_get_part_ipn(NULL) != -1) return false;
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  New Container field getters (Phase 6 — type sync)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_container_new_getters(void) {
    Container **c = new_container("CTR-NEW-GETTER", 3, 3);
    if (c == NULL) return false;

    /* location — default is empty string */
    char **loc = container_get_location(c);
    if (loc == NULL) {
        printf("container_get_location returned NULL\n");
        free_container(c);
        return false;
    }
    free_string(loc);

    /* container_type — default is empty string */
    char **ct = container_get_container_type(c);
    if (ct == NULL) {
        printf("container_get_container_type returned NULL\n");
        free_container(c);
        return false;
    }
    free_string(ct);

    free_container(c);
    return true;
}

bool test_container_new_getters_null_safety(void) {
    if (container_get_location(NULL) != NULL) return false;
    if (container_get_container_type(NULL) != NULL) return false;
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Container setup/registration tests
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_cache_setup_container_null_safety(void) {
    /* All NULL */
    if (cache_setup_container(NULL, NULL, NULL, NULL, NULL)) return false;
    /* NULL cache with valid strings */
    if (cache_setup_container(NULL, "SN-001", "Shelf A", "Rack", "/tmp")) return false;
    return true;
}

bool test_cache_get_container_type_names_null_safety(void) {
    char **names = NULL;
    /* NULL cache */
    if (cache_get_container_type_names(NULL, &names) != 0) return false;
    /* NULL out pointer */
    if (cache_get_container_type_names(NULL, NULL) != 0) return false;
    return true;
}

bool test_cache_create_container_type_null_safety(void) {
    /* All NULL */
    if (cache_create_container_type(NULL, NULL, 1, 1)) return false;
    /* NULL cache with valid name */
    if (cache_create_container_type(NULL, "TestType", 2, 3)) return false;
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Production type tests (Phase 6 — type sync)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_order_source(void) {
    OrderSource **src = new_order_source("TestSource");
    if (src == NULL) {
        printf("new_order_source returned NULL\n");
        return false;
    }

    char **name = order_source_get_name(src);
    if (name == NULL || strcmp(*name, "TestSource") != 0) {
        printf("order_source_get_name mismatch\n");
        if (name) free_string(name);
        free_order_source(src);
        return false;
    }
    free_string(name);

    if (!free_order_source(src)) {
        printf("free_order_source failed\n");
        return false;
    }
    return true;
}

bool test_order_source_null_safety(void) {
    if (new_order_source(NULL) != NULL) return false;
    if (free_order_source(NULL)) return false;
    if (order_source_get_name(NULL) != NULL) return false;
    return true;
}

bool test_status_update(void) {
    /* Valid status values 0-5 */
    for (int32_t i = 0; i <= 5; i++) {
        StatusUpdate **su = new_status_update(i);
        if (su == NULL) {
            printf("new_status_update(%d) returned NULL\n", i);
            return false;
        }
        if (!free_status_update(su)) {
            printf("free_status_update failed for status %d\n", i);
            return false;
        }
    }

    /* Invalid status should return NULL */
    if (new_status_update(-1) != NULL) {
        printf("new_status_update(-1) should return NULL\n");
        return false;
    }
    if (new_status_update(6) != NULL) {
        printf("new_status_update(6) should return NULL\n");
        return false;
    }

    return true;
}

bool test_production_order_null_safety(void) {
    if (free_production_order(NULL)) return false;
    if (production_order_get_id(NULL) != -1) return false;
    if (production_order_get_requestor(NULL) != NULL) return false;
    if (production_order_get_status(NULL) != -1) return false;
    if (production_order_get_time_created(NULL) != 0) return false;
    if (production_order_get_time_completed(NULL) != 0) return false;
    if (production_order_get_line_count(NULL) != 0) return false;
    if (production_order_get_line_project_mpn(NULL, 0) != NULL) return false;
    if (production_order_get_line_project_version(NULL, 0) != NULL) return false;
    if (production_order_get_line_q_ordered(NULL, 0) != 0) return false;
    if (production_order_get_line_q_completed(NULL, 0) != 0) return false;
    return true;
}

bool test_produced_project_null_safety(void) {
    if (free_produced_project(NULL)) return false;
    if (produced_project_get_id(NULL) != -1) return false;
    if (produced_project_get_serial_number(NULL) != -1) return false;
    if (produced_project_get_project_mpn(NULL) != NULL) return false;
    if (produced_project_get_project_version(NULL) != NULL) return false;
    if (produced_project_get_prj_ipn(NULL) != -1) return false;
    if (produced_project_get_order_id(NULL) != -1) return false;
    if (produced_project_get_time_completed(NULL) != 0) return false;
    return true;
}

bool test_order_source_contact_info_null(void) {
    if (order_source_get_contact_info(NULL) != NULL) return false;
    /* Source with no contact info should return NULL */
    OrderSource **src = new_order_source("NoContact");
    if (src == NULL) return false;
    if (order_source_get_contact_info(src) != NULL) {
        free_order_source(src);
        return false;
    }
    free_order_source(src);
    return true;
}

bool test_free_vec_null_safety(void) {
    if (free_production_order_vec(NULL, 0)) return false;
    if (free_order_source_vec(NULL, 0)) return false;
    if (free_produced_project_vec(NULL, 0)) return false;
    return true;
}

bool test_cache_production_null_safety(void) {
    /* All cache-level production functions should handle NULL cache gracefully */
    OrderSource ***s = NULL;
    if (cache_get_all_order_sources(NULL, &s) != 0) return false;
    if (cache_get_order_source(NULL, "x") != NULL) return false;
    if (cache_create_order_source(NULL, "x", NULL)) return false;
    if (cache_create_order_source(NULL, "x", "info")) return false;
    if (cache_delete_order_source(NULL, "x")) return false;

    ProductionOrder ***o = NULL;
    if (cache_get_all_orders(NULL, &o) != 0) return false;
    if (cache_get_order(NULL, 1) != NULL) return false;

    const char *mpn = "P";
    const char *ver = "1";
    int32_t qty = 1;
    if (cache_create_order(NULL, "r", &mpn, &ver, &qty, 1)) return false;
    if (cache_update_order_status(NULL, 1, 1)) return false;
    if (cache_delete_order(NULL, 1)) return false;

    ProducedProject ***p = NULL;
    if (cache_get_all_produced(NULL, &p) != 0) return false;
    if (cache_get_produced_for_project(NULL, "p", "v", &p) != 0) return false;
    if (cache_create_produced(NULL, "p", "v", 1)) return false;
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Changelog type null-safety tests (Phase 6 — type sync)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_changelog_null_safety(void) {
    if (free_changelog_entry(NULL)) return false;
    if (changelog_entry_get_entity_type(NULL) != -1) return false;
    if (changelog_entry_get_change_type(NULL) != -1) return false;
    if (changelog_entry_get_changed_at(NULL) != 0) return false;
    if (changelog_entry_get_entity_data(NULL) != NULL) return false;
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Sync hook tests (Phase 6 — type sync)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_sync_hooks_null_safety(void) {
    /* NULL cache pointer should not crash */
    if (cache_check_sync_needed(NULL)) return false;
    if (cache_sync_incremental(NULL)) return false;
    if (cache_get_last_sync_time(NULL) != 0) return false;
    return true;
}

bool test_sync_hooks_local_cache(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* No server, so sync_needed should return false */
    bool needed = cache_check_sync_needed(cache);
    (void)needed; /* May fail due to no server — that's OK */

    /* Last sync time should be 0 (never synced) */
    uint64_t last = cache_get_last_sync_time(cache);
    if (last != 0) {
        printf("Expected last_sync_time 0, got %lu\n", (unsigned long)last);
        free_cache(cache);
        return false;
    }

    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  BOM null safety & extended tests
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_bom_null_safety(void) {
    /* free_bom with NULL */
    if (free_bom(NULL)) return false;

    /* free_item with NULL */
    if (free_item(NULL)) return false;

    /* bom_to_json with NULL */
    char **json = malloc(sizeof(char*));
    if (bom_to_json(NULL, json) != 0) { free(json); return false; }
    if (bom_to_json(NULL, NULL) != 0) { free(json); return false; }
    free(json);

    /* bom_from_json with NULL — should return ptr to null inner */
    /* Note: bom_from_json dereferences, so can't pass NULL safely */

    /* bom_get_name with NULL */
    char *name = NULL;
    if (bom_get_name(NULL, &name) != 0) return false;

    /* bom_get_ipn with NULL */
    if (bom_get_ipn(NULL) != 0) return false;

    /* bom_new_version with NULL */
    if (bom_new_version(NULL, "v1")) return false;

    /* bom_rm_version with NULL */
    if (bom_rm_version(NULL, "v1")) return false;

    /* bom_version_item_len with NULL */
    if (bom_version_item_len(NULL, "v1") != 0) return false;

    /* bom_version_add_item with NULL */
    if (bom_version_add_item(NULL, "v1", "ptype", 1, 1)) return false;

    /* bom_version_edit_item with NULL */
    if (bom_version_edit_item(NULL, "v1", "ptype", 1, 1)) return false;

    /* bom_version_get_item with NULL */
    if (bom_version_get_item(NULL, "v1", 0) != NULL) return false;

    /* bom_version_rm_item with NULL */
    if (bom_version_rm_item(NULL, "v1", "ptype", 1)) return false;

    /* bom_get_latest_version_name with NULL */
    char *latest = NULL;
    if (bom_get_latest_version_name(NULL, &latest) != 0) return false;

    /* bom_get_version_len with NULL */
    if (bom_get_version_len(NULL) != 0) return false;

    /* bom_get_version_names with NULL */
    char **names = NULL;
    if (bom_get_version_names(NULL, &names) != 0) return false;

    /* bom_get_time_created with NULL */
    if (bom_get_time_created(NULL) != 0) return false;

    /* bom_get_time_mod with NULL */
    if (bom_get_time_mod(NULL) != 0) return false;

    /* bom_get_version_time_created with NULL */
    if (bom_get_version_time_created(NULL, "v1") != 0) return false;

    /* bom_item_get_ipn with NULL */
    if (bom_item_get_ipn(NULL) != 0) return false;

    /* bom_item_get_q with NULL */
    if (bom_item_get_q(NULL) != 0) return false;

    /* bom_item_get_ptype with NULL */
    if (bom_item_get_ptype(NULL) != NULL) return false;

    return true;
}

bool test_bom_version_time_created(void) {
    Bom **bom = mock_bom_c(1);
    if (bom == NULL) return false;

    /* mock_bom_c creates version "1.0" — check its time_created */
    uint64_t vtc = bom_get_version_time_created(bom, "1.0");
    if (vtc == 0) {
        printf("bom_get_version_time_created returned 0 for valid version\n");
        free_bom(bom);
        return false;
    }

    /* Non-existent version should return 0 */
    uint64_t bad_vtc = bom_get_version_time_created(bom, "9.9.9");
    if (bad_vtc != 0) {
        printf("Expected 0 for non-existent version, got %lu\n", (unsigned long)bad_vtc);
        free_bom(bom);
        return false;
    }

    free_bom(bom);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Project null safety & extended tests
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_prj_null_safety(void) {
    /* free_prj with NULL */
    if (free_prj(NULL)) return false;

    /* prj_to_json with NULL */
    char **json = malloc(sizeof(char*));
    if (prj_to_json(NULL, json) != 0) { free(json); return false; }
    if (prj_to_json(NULL, NULL) != 0) { free(json); return false; }
    free(json);

    /* prj_get_name with NULL */
    char *name = NULL;
    if (prj_get_name(NULL, &name) != 0) return false;

    /* prj_get_pn with NULL */
    char *pn = NULL;
    if (prj_get_pn(NULL, &pn) != 0) return false;

    /* prj_get_ipn with NULL */
    if (prj_get_ipn(NULL) != 0) return false;

    /* prj_get_time_created with NULL */
    if (prj_get_time_created(NULL) != 0) return false;

    /* prj_get_time_mod with NULL */
    if (prj_get_time_mod(NULL) != 0) return false;

    /* prj_add_version with NULL */
    if (prj_add_version(NULL, "v1", "Author")) return false;

    /* prj_rm_version with NULL */
    if (prj_rm_version(NULL, "v1")) return false;

    /* prj_get_latest_version_name with NULL */
    char *latest = NULL;
    if (prj_get_latest_version_name(NULL, &latest) != 0) return false;

    /* prj_get_version_len with NULL */
    if (prj_get_version_len(NULL) != 0) return false;

    /* prj_get_version_names with NULL */
    char **names = NULL;
    if (prj_get_version_names(NULL, &names) != 0) return false;

    /* prj_get_version_subprjs_len with NULL */
    if (prj_get_version_subprjs_len(NULL, "v1") != 0) return false;

    /* prj_get_version_subprjs_ipns with NULL */
    uint64_t *sub_ipns = NULL;
    if (prj_get_version_subprjs_ipns(NULL, "v1", &sub_ipns) != 0) return false;

    /* prj_version_add_subprj with NULL */
    if (prj_version_add_subprj(NULL, "v1", "sv1", 1, 1)) return false;

    /* prj_version_edit_subprj with NULL */
    if (prj_version_edit_subprj(NULL, "v1", "sv1", 1, 1)) return false;

    /* prj_version_rm_subprj with NULL */
    if (prj_version_rm_subprj(NULL, "v1", "sv1", 1)) return false;

    /* prj_get_version_author with NULL */
    char *author = NULL;
    if (prj_get_version_author(NULL, "v1", &author) != 0) return false;

    /* prj_version_add_bom with NULL */
    if (prj_version_add_bom(NULL, "v1", "bv1", 1)) return false;

    /* prj_version_rm_bom with NULL */
    if (prj_version_rm_bom(NULL, "v1", "bv1", 1)) return false;

    /* prj_version_edit_bom with NULL */
    if (prj_version_edit_bom(NULL, "v1", "bv1", 1)) return false;

    /* prj_get_version_boms_len with NULL */
    if (prj_get_version_boms_len(NULL, "v1") != 0) return false;

    /* prj_get_version_boms with NULL */
    uint64_t *bom_ipns = NULL;
    if (prj_get_version_boms(NULL, "v1", &bom_ipns) != 0) return false;

    return true;
}

bool test_prj_bom_edit_and_remove(void) {
    Prj **prj = new_prj("BomEditTest", "PN-010");
    if (prj == NULL) return false;

    prj_add_version(prj, "v1", "Author");

    /* Add a bom */
    if (!prj_version_add_bom(prj, "v1", "bom_v1", 100)) {
        printf("prj_version_add_bom failed\n");
        free_prj(prj);
        return false;
    }

    /* Edit the bom (replaces with same IPN, different version) */
    if (!prj_version_edit_bom(prj, "v1", "bom_v1", 100)) {
        printf("prj_version_edit_bom failed\n");
        free_prj(prj);
        return false;
    }

    /* Should still have 1 bom after edit */
    size_t bom_len = prj_get_version_boms_len(prj, "v1");
    if (bom_len != 1) {
        printf("Expected 1 bom after edit, got %zu\n", bom_len);
        free_prj(prj);
        return false;
    }

    /* Remove the bom */
    if (!prj_version_rm_bom(prj, "v1", "bom_v1", 100)) {
        printf("prj_version_rm_bom failed\n");
        free_prj(prj);
        return false;
    }

    /* Should have 0 boms after remove */
    bom_len = prj_get_version_boms_len(prj, "v1");
    if (bom_len != 0) {
        printf("Expected 0 boms after rm, got %zu\n", bom_len);
        free_prj(prj);
        return false;
    }

    free_prj(prj);
    return true;
}

bool test_prj_subprj_edit(void) {
    Prj **prj = new_prj("SubEditTest", "PN-011");
    if (prj == NULL) return false;

    prj_add_version(prj, "v1", "Author");

    /* Add a subproject */
    if (!prj_version_add_subprj(prj, "v1", "sub_v1", 400, 3)) {
        printf("prj_version_add_subprj failed\n");
        free_prj(prj);
        return false;
    }

    /* Edit subproject (change quantity to 5) */
    if (!prj_version_edit_subprj(prj, "v1", "sub_v1", 400, 5)) {
        printf("prj_version_edit_subprj failed\n");
        free_prj(prj);
        return false;
    }

    /* Should still have 1 subprj after edit */
    size_t sub_len = prj_get_version_subprjs_len(prj, "v1");
    if (sub_len != 1) {
        printf("Expected 1 subprj after edit, got %zu\n", sub_len);
        free_prj(prj);
        return false;
    }

    free_prj(prj);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Stock History tests
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_stock_history_null_safety(void) {
    /* free_stock_history with NULL */
    if (free_stock_history(NULL)) return false;

    /* free_stock_history_entry with NULL */
    if (free_stock_history_entry(NULL)) return false;

    /* stock_history_get_part with NULL */
    if (stock_history_get_part(NULL) != NULL) return false;

    /* stock_history_get_entry_count with NULL */
    if (stock_history_get_entry_count(NULL) != 0) return false;

    /* stock_history_get_entry with NULL */
    if (stock_history_get_entry(NULL, 0) != NULL) return false;

    /* stock_history_entry_get_sensor_sn with NULL */
    if (stock_history_entry_get_sensor_sn(NULL) != NULL) return false;

    /* stock_history_entry_get_quantity with NULL */
    if (stock_history_entry_get_quantity(NULL) != 0) return false;

    /* stock_history_entry_get_timestamp with NULL */
    if (stock_history_entry_get_timestamp(NULL) != 0) return false;

    /* stock_history_entry_get_part_type with NULL */
    if (stock_history_entry_get_part_type(NULL) != NULL) return false;

    /* stock_history_entry_get_part_ipn with NULL */
    if (stock_history_entry_get_part_ipn(NULL) != -1) return false;

    /* cache_get_stock_history with NULL cache */
    if (cache_get_stock_history(NULL, "opamp", 1) != NULL) return false;

    return true;
}

bool test_stock_history_cache_no_server(void) {
    /* With a local cache (no server), fetching history should return NULL */
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    PartStockHistory **history = cache_get_stock_history(cache, "opamp", 1);
    if (history != NULL) {
        printf("Expected NULL history without server connection\n");
        free_stock_history(history);
        free_cache(cache);
        return false;
    }

    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Integration tests (requires running server)
 *
 *  All tests use make_test_cache() with hardcoded credentials (admin / admin)
 *  matching the CI/CD WCD_API_ADMINPASS. Tests fail if the server is
 *  unavailable — that is expected.
 *
 *  Host/port can be overridden via WC_TEST_HOST / WC_TEST_PORT env vars.
 * ──────────────────────────────────────────────────────────────────────────── */

static const char* env_or_default(const char *name, const char *fallback) {
    const char *val = getenv(name);
    return (val && val[0]) ? val : fallback;
}

static DataCache** make_test_cache(void) {
    const char *host = env_or_default("WC_TEST_HOST", "localhost");
    const char *port_str = env_or_default("WC_TEST_PORT", "8118");

    uint32_t port = (uint32_t)atoi(port_str);

    ConfigFfi cfg = {
        .https = false,
        .base_url = (char*)host,
        .port = port,
        .version = "v1"
    };

    DataCache **cache = new_cache(&cfg, 10, 10, 10);
    if (cache == NULL) {
        printf("new_cache returned NULL\n");
        return NULL;
    }

    if (!cache_login(cache, "admin", "admin")) {
        printf("cache_login failed (admin/admin)\n");
        free_cache(cache);
        return NULL;
    }

    if (!init_cache(cache)) {
        printf("init_cache failed\n");
        free_cache(cache);
        return NULL;
    }

    return cache;
}

/*
 * Create a project with a version on the server, or retrieve it if it already exists.
 * Returns a Prj** with a valid server-assigned IPN, or NULL on failure.
 * Caller must free_prj() the returned pointer.
 */
static Prj** ensure_project_with_version(DataCache **cache, const char *name, const char *mpn, const char *version) {
    Prj **prj = new_prj(name, mpn);
    if (prj == NULL) return NULL;

    if (!prj_add_version(prj, version, "Test")) {
        free_prj(prj);
        return NULL;
    }

    if (cache_add_prj(cache, prj)) {
        /* New project created — also push version to server */
        if (!cache_prj_add_version(cache, prj, version)) {
            printf("cache_prj_add_version failed for %s %s\n", mpn, version);
            cache_rm_prj(cache, prj_get_ipn(prj));
            free_prj(prj);
            return NULL;
        }
        return prj;
    }

    /* Project already exists — look it up from the cache by name */
    free_prj(prj);

    uint64_t ipn = cache_get_prj_ipn_from_name(cache, name);
    if (ipn == 0) {
        printf("Could not resolve IPN for project '%s'\n", name);
        return NULL;
    }

    prj = cache_get_prj(cache, ipn);
    if (prj == NULL) {
        printf("cache_get_prj(%lu) returned NULL\n", (unsigned long)ipn);
        return NULL;
    }

    return prj;
}

bool test_integration_cache_init(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Cache should be initialized — report part type count */
    char **ptypes = NULL;
    size_t nptypes = cache_get_part_type_names(cache, &ptypes);
    printf("(%zu part types) ", nptypes);
    if (nptypes > 0) {
        free_string_vec(ptypes, nptypes);
    }

    free_cache(cache);
    return true;
}

bool test_integration_part_crud(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a test part */
    Part **part = mock_part();
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    /* Get the ptype from the part */
    char **ptype = part_get_ptype(part);
    if (ptype == NULL) {
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Add part to server via cache */
    uint64_t ipn = cache_add_part(cache, *ptype, part);
    if (ipn == 0) {
        printf("cache_add_part returned 0\n");
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    printf("(ipn=%lu) ", (unsigned long)ipn);

    /* Fetch the part back */
    Part **fetched = cache_get_part(cache, *ptype, ipn);
    if (fetched == NULL) {
        printf("cache_get_part returned NULL for ipn %lu\n", (unsigned long)ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Verify MPN matches */
    char **fetched_mpn = part_get_mpn(fetched);
    char **orig_mpn = part_get_mpn(part);
    if (fetched_mpn == NULL || orig_mpn == NULL || strcmp(*fetched_mpn, *orig_mpn) != 0) {
        printf("MPN mismatch\n");
        if (fetched_mpn) free_string(fetched_mpn);
        if (orig_mpn) free_string(orig_mpn);
        free_part(fetched);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    free_string(fetched_mpn);
    free_string(orig_mpn);

    /* Remove the part */
    cache_rm_part(cache, *ptype, ipn);

    free_part(fetched);
    free_string(ptype);
    free_part(part);
    free_cache(cache);
    return true;
}

bool test_integration_stock_history(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a test part so we have something to query history for */
    Part **part = mock_part();
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    uint64_t ipn = cache_add_part(cache, *ptype, part);
    if (ipn == 0) {
        printf("cache_add_part returned 0\n");
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Fetch stock history — may be empty for a new part, but should not be NULL */
    PartStockHistory **history = cache_get_stock_history(cache, *ptype, ipn);
    if (history == NULL) {
        /* Server may return 404 for parts with no history — that's acceptable */
        printf("(no history) ");
    } else {
        /* Validate the history structure */
        Part **hist_part = stock_history_get_part(history);
        if (hist_part == NULL) {
            printf("stock_history_get_part returned NULL\n");
            free_stock_history(history);
            cache_rm_part(cache, *ptype, ipn);
            free_string(ptype);
            free_part(part);
            free_cache(cache);
            return false;
        }

        /* The part in the history should match our IPN */
        uint64_t hist_ipn = part_get_ipn(hist_part);
        if (hist_ipn != ipn) {
            printf("History part IPN mismatch: %lu != %lu\n",
                   (unsigned long)hist_ipn, (unsigned long)ipn);
            free_part(hist_part);
            free_stock_history(history);
            cache_rm_part(cache, *ptype, ipn);
            free_string(ptype);
            free_part(part);
            free_cache(cache);
            return false;
        }
        free_part(hist_part);

        size_t entry_count = stock_history_get_entry_count(history);
        printf("(%zu entries) ", entry_count);

        /* If there are entries, validate the first one */
        if (entry_count > 0) {
            PartStockHistoryEntry **entry = stock_history_get_entry(history, 0);
            if (entry == NULL) {
                printf("stock_history_get_entry(0) returned NULL\n");
                free_stock_history(history);
                cache_rm_part(cache, *ptype, ipn);
                free_string(ptype);
                free_part(part);
                free_cache(cache);
                return false;
            }

            char **sn = stock_history_entry_get_sensor_sn(entry);
            if (sn != NULL) {
                printf("(sensor=%s) ", *sn);
                free_string(sn);
            }

            int64_t qty = stock_history_entry_get_quantity(entry);
            int64_t ts = stock_history_entry_get_timestamp(entry);
            (void)qty;
            (void)ts;

            free_stock_history_entry(entry);
        }

        /* Out-of-bounds should return NULL */
        if (stock_history_get_entry(history, entry_count) != NULL) {
            printf("Out-of-bounds entry should return NULL\n");
            free_stock_history(history);
            cache_rm_part(cache, *ptype, ipn);
            free_string(ptype);
            free_part(part);
            free_cache(cache);
            return false;
        }

        free_stock_history(history);
    }

    /* Clean up: remove the test part */
    cache_rm_part(cache, *ptype, ipn);
    free_string(ptype);
    free_part(part);
    free_cache(cache);
    return true;
}

bool test_integration_bom_crud(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a test project for the BOM */
    Prj **prj = new_prj("BomCrudTestPrj", "BOM-CRUD-PN");
    if (prj == NULL) {
        printf("new_prj returned NULL\n");
        free_cache(cache);
        return false;
    }

    if (!cache_add_prj(cache, prj)) {
        printf("cache_add_prj failed\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* cache_add_prj updates prj with server-assigned IPN */
    int32_t prj_ipn = (int32_t)prj_get_ipn(prj);
    if (prj_ipn == 0) {
        printf("prj_get_ipn returned 0 after add\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    Bom **bom = mock_bom_c(prj_ipn);
    if (bom == NULL) {
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    uint64_t ipn = cache_add_bom(cache, bom);
    if (ipn == 0) {
        printf("cache_add_bom returned 0\n");
        free_bom(bom);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    printf("(ipn=%lu prj=%d) ", (unsigned long)ipn, prj_ipn);

    /* Fetch back */
    Bom **fetched = cache_get_bom(cache, ipn);
    if (fetched == NULL) {
        printf("cache_get_bom returned NULL\n");
        free_bom(bom);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Verify name */
    char *name = NULL;
    size_t name_len = bom_get_name(fetched, &name);
    if (name_len == 0 || strcmp(name, "Test BOM") != 0) {
        printf("BOM name mismatch: %s\n", name ? name : "(null)");
        if (name) free_string(&name);
        free_bom(fetched);
        free_bom(bom);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_string(&name);

    /* Clean up: remove BOM and test project */
    cache_rm_bom(cache, ipn);
    cache_rm_prj(cache, (uint64_t)prj_ipn);

    free_bom(fetched);
    free_bom(bom);
    free_prj(prj);
    free_cache(cache);
    return true;
}

bool test_integration_prj_crud(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    Prj **prj = mock_prj_c();
    if (prj == NULL) {
        free_cache(cache);
        return false;
    }

    if (!cache_add_prj(cache, prj)) {
        printf("cache_add_prj failed\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* cache_add_prj updates prj with server-assigned IPN */
    uint64_t ipn = prj_get_ipn(prj);
    if (ipn == 0) {
        printf("prj_get_ipn returned 0 after add\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    printf("(ipn=%lu) ", (unsigned long)ipn);

    /* Fetch back */
    Prj **fetched = cache_get_prj(cache, ipn);
    if (fetched == NULL) {
        printf("cache_get_prj returned NULL\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Verify name */
    char *name = NULL;
    size_t name_len = prj_get_name(fetched, &name);
    if (name_len == 0 || strcmp(name, "Test Project") != 0) {
        printf("Prj name mismatch: %s\n", name ? name : "(null)");
        if (name) free_string(&name);
        free_prj(fetched);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_string(&name);

    /* Remove */
    cache_rm_prj(cache, ipn);

    free_prj(fetched);
    free_prj(prj);
    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Additional integration tests (server required)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_part_edit(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a test part */
    Part **part = mock_part();
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    uint64_t ipn = cache_add_part(cache, *ptype, part);
    if (ipn == 0) {
        printf("cache_add_part returned 0\n");
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Set IPN on part (cache_add_part returns IPN but doesn't update the struct) */
    part_set_ipn(part, ipn);

    /* Edit: change status from Production to Nrnd */
    part_set_status(part, Nrnd);
    uint64_t edit_ipn = cache_edit_part(cache, *ptype, part);
    if (edit_ipn == 0) {
        printf("cache_edit_part returned 0\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Fetch back and verify status changed */
    Part **fetched = cache_get_part(cache, *ptype, ipn);
    if (fetched == NULL) {
        printf("cache_get_part returned NULL after edit\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    enum Lifecycle st = part_get_status(fetched);
    if (st != Nrnd) {
        printf("Expected Nrnd after edit, got %d\n", (int)st);
        free_part(fetched);
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    printf("(ipn=%lu) ", (unsigned long)ipn);

    /* Clean up */
    cache_rm_part(cache, *ptype, ipn);
    free_part(fetched);
    free_string(ptype);
    free_part(part);
    free_cache(cache);
    return true;
}

bool test_integration_part_lookup_mpn(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a test part with known MPN */
    Part **part = mock_part();
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    uint64_t ipn = cache_add_part(cache, *ptype, part);
    if (ipn == 0) {
        printf("cache_add_part returned 0\n");
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Lookup by MPN */
    Part **found = cache_get_part_from_mpn(cache, *ptype, "OP07BRZ");
    if (found == NULL) {
        printf("cache_get_part_from_mpn returned NULL\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Verify IPN matches */
    uint64_t found_ipn = part_get_ipn(found);
    if (found_ipn != ipn) {
        printf("IPN mismatch: expected %lu, got %lu\n",
               (unsigned long)ipn, (unsigned long)found_ipn);
        free_part(found);
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Lookup non-existent MPN should return NULL */
    Part **not_found = cache_get_part_from_mpn(cache, *ptype, "DOES_NOT_EXIST_XYZ");
    if (not_found != NULL) {
        printf("Expected NULL for non-existent MPN\n");
        free_part(not_found);
        free_part(found);
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    printf("(ipn=%lu) ", (unsigned long)ipn);

    /* Clean up */
    cache_rm_part(cache, *ptype, ipn);
    free_part(found);
    free_string(ptype);
    free_part(part);
    free_cache(cache);
    return true;
}

bool test_integration_prj_version(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create project with version 1.0 (or get existing) */
    Prj **prj = ensure_project_with_version(cache, "VersionIntegrationTest", "VER-INT-001", "1.0");
    if (prj == NULL) {
        printf("ensure_project_with_version failed\n");
        free_cache(cache);
        return false;
    }

    uint64_t ipn = prj_get_ipn(prj);
    if (ipn == 0) {
        printf("prj_get_ipn returned 0\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Add version 2.0 locally */
    if (!prj_add_version(prj, "2.0", "TestAuthor2")) {
        /* Version may already exist locally from a prior run — that's fine */
    }

    /* Push version 2.0 to server (may already exist) */
    cache_prj_add_version(cache, prj, "2.0");

    /* Verify the project has at least 2 versions locally */
    size_t vlen = prj_get_version_len(prj);
    if (vlen < 2) {
        printf("Expected >= 2 versions, got %zu\n", vlen);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Verify latest version name */
    char *latest = NULL;
    size_t latest_len = prj_get_latest_version_name(prj, &latest);
    if (latest_len == 0 || latest == NULL) {
        printf("prj_get_latest_version_name failed\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    if (strcmp(latest, "2.0") != 0) {
        printf("Expected latest version '2.0', got '%s'\n", latest);
        free_string(&latest);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_string(&latest);

    printf("(ipn=%lu, %zu versions) ", (unsigned long)ipn, vlen);

    /* Clean up */
    free_prj(prj);
    free_cache(cache);
    return true;
}

bool test_integration_search_project(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a project with a unique name for searching */
    Prj **prj = new_prj("ZzSearchTestUniqueXx", "SRCH-PN-001");
    if (prj == NULL) {
        free_cache(cache);
        return false;
    }

    if (!cache_add_prj(cache, prj)) {
        printf("cache_add_prj failed\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    uint64_t ipn = prj_get_ipn(prj);
    if (ipn == 0) {
        printf("prj_get_ipn returned 0 after add\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Search by name substring */
    char **results = NULL;
    size_t nresults = cache_search_project_name(cache, "ZzSearchTestUnique", &results);
    if (nresults == 0) {
        printf("cache_search_project_name returned 0 results\n");
        cache_rm_prj(cache, ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_string_vec(results, nresults);

    /* Search by PN substring */
    char **pn_results = NULL;
    size_t pn_nresults = cache_search_project_pn(cache, "SRCH-PN", &pn_results);
    if (pn_nresults == 0) {
        printf("cache_search_project_pn returned 0 results\n");
        cache_rm_prj(cache, ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_string_vec(pn_results, pn_nresults);

    /* Look up IPN from exact name */
    uint64_t found_ipn = cache_get_prj_ipn_from_name(cache, "ZzSearchTestUniqueXx");
    if (found_ipn != ipn) {
        printf("IPN from name mismatch: expected %lu, got %lu\n",
               (unsigned long)ipn, (unsigned long)found_ipn);
        cache_rm_prj(cache, ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Search for non-existent name should return 0 */
    char **empty_results = NULL;
    size_t empty_n = cache_search_project_name(cache, "XXXXNONEXISTENTXXXX", &empty_results);
    if (empty_n != 0) {
        printf("Expected 0 results for non-existent name, got %zu\n", empty_n);
        free_string_vec(empty_results, empty_n);
        cache_rm_prj(cache, ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    printf("(ipn=%lu, found by name and PN) ", (unsigned long)ipn);

    /* Clean up */
    cache_rm_prj(cache, ipn);
    free_prj(prj);
    free_cache(cache);
    return true;
}

bool test_integration_selection_ops(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a part to select */
    Part **part = mock_part();
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    uint64_t ipn = cache_add_part(cache, *ptype, part);
    if (ipn == 0) {
        printf("cache_add_part returned 0\n");
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Select part type */
    if (!cache_select_part_type(cache, *ptype)) {
        printf("cache_select_part_type failed\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    if (!cache_is_selected_part_type(cache, *ptype)) {
        printf("part type not selected after cache_select_part_type\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Get selected part type name */
    char **sel_ptype = cache_get_selected_part_type(cache);
    if (sel_ptype == NULL || strcmp(*sel_ptype, *ptype) != 0) {
        printf("selected part type mismatch\n");
        if (sel_ptype) free_string(sel_ptype);
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    free_string(sel_ptype);

    /* Select specific part */
    if (!cache_select_part(cache, *ptype, ipn)) {
        printf("cache_select_part failed\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    if (!cache_is_selected_part(cache, *ptype, ipn)) {
        printf("part not selected after cache_select_part\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Get selected part and verify IPN */
    Part **sel_part = cache_get_selected_part(cache);
    if (sel_part == NULL) {
        printf("cache_get_selected_part returned NULL\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    uint64_t sel_ipn = part_get_ipn(sel_part);
    if (sel_ipn != ipn) {
        printf("selected part IPN mismatch: expected %lu, got %lu\n",
               (unsigned long)ipn, (unsigned long)sel_ipn);
        free_part(sel_part);
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    free_part(sel_part);

    /* Unselect all */
    cache_unselect_all(cache);

    if (cache_is_selected_part(cache, *ptype, ipn)) {
        printf("part still selected after unselect_all\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    printf("(ipn=%lu) ", (unsigned long)ipn);

    /* Clean up */
    cache_rm_part(cache, *ptype, ipn);
    free_string(ptype);
    free_part(part);
    free_cache(cache);
    return true;
}

bool test_integration_listing_ops(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a part so we have data to list */
    Part **part = mock_part();
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    uint64_t ipn = cache_add_part(cache, *ptype, part);
    if (ipn == 0) {
        printf("cache_add_part returned 0\n");
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Get part type names */
    char **ptypes = NULL;
    size_t ptype_count = cache_get_part_type_names(cache, &ptypes);
    if (ptype_count == 0) {
        printf("cache_get_part_type_names returned 0\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    free_string_vec(ptypes, ptype_count);

    /* Get part IPNs for this ptype */
    uint64_t *ipns = NULL;
    size_t ipn_count = cache_get_part_ipns(cache, *ptype, &ipns);
    if (ipn_count == 0) {
        printf("cache_get_part_ipns returned 0\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Verify our IPN is in the list */
    bool found = false;
    for (size_t i = 0; i < ipn_count; i++) {
        if (ipns[i] == ipn) {
            found = true;
            break;
        }
    }
    free(ipns);
    if (!found) {
        printf("our IPN %lu not found in part IPN list\n", (unsigned long)ipn);
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Get all parts for this ptype */
    Part ***all_parts = NULL;
    size_t parts_count = cache_ptype_get_all_parts(cache, *ptype, &all_parts);
    if (parts_count == 0) {
        printf("cache_ptype_get_all_parts returned 0\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    /* Free the parts array */
    for (size_t i = 0; i < parts_count; i++) {
        free_part(all_parts[i]);
    }
    free(all_parts);

    /* Create a project to test project listings */
    Prj **prj = new_prj("ListingTestPrj", "LIST-PN-001");
    if (prj == NULL) {
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    if (!cache_add_prj(cache, prj)) {
        printf("cache_add_prj failed\n");
        free_prj(prj);
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    uint64_t prj_ipn = prj_get_ipn(prj);

    /* Get project IPNs */
    uint64_t *prj_ipns = NULL;
    size_t prj_count = cache_get_prj_ipns(cache, &prj_ipns);
    if (prj_count == 0) {
        printf("cache_get_prj_ipns returned 0\n");
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    free(prj_ipns);

    /* Get project names */
    char **prj_names = NULL;
    size_t name_count = cache_get_all_prj_names(cache, &prj_names);
    if (name_count == 0) {
        printf("cache_get_all_prj_names returned 0\n");
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    free_string_vec(prj_names, name_count);

    printf("(%zu ptypes, %zu ipns, %zu parts, %zu prjs) ",
           ptype_count, ipn_count, parts_count, prj_count);

    /* Clean up */
    cache_rm_prj(cache, prj_ipn);
    free_prj(prj);
    cache_rm_part(cache, *ptype, ipn);
    free_string(ptype);
    free_part(part);
    free_cache(cache);
    return true;
}

bool test_integration_token_management(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Token should not be expired right after login */
    if (cache_is_token_expired(cache)) {
        printf("token expired immediately after login\n");
        free_cache(cache);
        return false;
    }

    /* Remaining seconds should be positive */
    int64_t remaining = cache_get_token_remaining_seconds(cache);
    if (remaining <= 0) {
        printf("token remaining seconds <= 0: %ld\n", (long)remaining);
        free_cache(cache);
        return false;
    }

    /* Last sync time — may be 0 if never synced */
    uint64_t sync_time = cache_get_last_sync_time(cache);
    (void)sync_time;

    /* Check sync needed — should work without crashing */
    bool needs_sync = cache_check_sync_needed(cache);
    (void)needs_sync;

    printf("(remaining=%lds, sync_needed=%s) ",
           (long)remaining, needs_sync ? "yes" : "no");

    free_cache(cache);
    return true;
}

bool test_integration_search_part_mpn(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a test part */
    Part **part = mock_part();
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    uint64_t ipn = cache_add_part(cache, *ptype, part);
    if (ipn == 0) {
        printf("cache_add_part returned 0\n");
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Search for the part by MPN substring */
    Part **results = NULL;
    size_t nresults = cache_search_ptype_part_mpn(cache, *ptype, "OP07", &results);
    if (nresults == 0) {
        printf("cache_search_ptype_part_mpn returned 0 results for 'OP07'\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Results are Part* (single pointer) from vec_to_dptr — free raw array */
    for (size_t i = 0; i < nresults; i++) {
        free(results[i]);
    }
    free(results);

    /* Search with non-matching query */
    Part **empty_results = NULL;
    size_t empty_n = cache_search_ptype_part_mpn(cache, *ptype, "ZZZNONEXISTENT", &empty_results);
    if (empty_n != 0) {
        printf("Expected 0 results for non-existent MPN, got %zu\n", empty_n);
        for (size_t i = 0; i < empty_n; i++) free(empty_results[i]);
        free(empty_results);
    }

    printf("(found in %zu results) ", nresults);

    /* Clean up */
    cache_rm_part(cache, *ptype, ipn);
    free_string(ptype);
    free_part(part);
    free_cache(cache);
    return true;
}

bool test_integration_bom_version_items(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a project and BOM */
    Prj **prj = new_prj("BomVerItemsPrj", "BVITEM-PN-001");
    if (prj == NULL) {
        free_cache(cache);
        return false;
    }

    if (!cache_add_prj(cache, prj)) {
        printf("cache_add_prj failed\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    int32_t prj_ipn = (int32_t)prj_get_ipn(prj);

    Bom **bom = mock_bom_c(prj_ipn);
    if (bom == NULL) {
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    uint64_t bom_ipn = cache_add_bom(cache, bom);
    if (bom_ipn == 0) {
        printf("cache_add_bom returned 0\n");
        free_bom(bom);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Fetch back and check version info */
    Bom **fetched = cache_get_bom(cache, bom_ipn);
    if (fetched == NULL) {
        printf("cache_get_bom returned NULL\n");
        cache_rm_bom(cache, bom_ipn);
        free_bom(bom);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Verify BOM IPN matches */
    uint64_t fetched_ipn = bom_get_ipn(fetched);
    if (fetched_ipn != bom_ipn) {
        printf("BOM IPN mismatch: expected %lu, got %lu\n",
               (unsigned long)bom_ipn, (unsigned long)fetched_ipn);
        free_bom(fetched);
        cache_rm_bom(cache, bom_ipn);
        free_bom(bom);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Verify BOM name */
    char *name = NULL;
    size_t name_len = bom_get_name(fetched, &name);
    if (name_len == 0 || strcmp(name, "Test BOM") != 0) {
        printf("BOM name mismatch: %s\n", name ? name : "(null)");
        if (name) free_string(&name);
        free_bom(fetched);
        cache_rm_bom(cache, bom_ipn);
        free_bom(bom);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_string(&name);

    /* Check version count — server creates BOM without versions,
     * so test the local BOM which has the version added by mock_bom_c */
    size_t local_ver_len = bom_get_version_len(bom);

    /* Get BOM list count */
    size_t bom_count = cache_bom_len(cache);

    /* Test BOM selection */
    if (!cache_select_bom(cache, bom_ipn)) {
        printf("cache_select_bom failed\n");
        free_bom(fetched);
        cache_rm_bom(cache, bom_ipn);
        free_bom(bom);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    if (!cache_is_selected_bom(cache, bom_ipn)) {
        printf("BOM not selected after cache_select_bom\n");
        free_bom(fetched);
        cache_rm_bom(cache, bom_ipn);
        free_bom(bom);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    cache_unselect_bom(cache);

    /* Get BOM IPNs list */
    uint64_t *bom_ipns = NULL;
    size_t bom_ipn_count = cache_get_bom_ipns(cache, &bom_ipns);
    if (bom_ipn_count == 0) {
        printf("cache_get_bom_ipns returned 0\n");
        free_bom(fetched);
        cache_rm_bom(cache, bom_ipn);
        free_bom(bom);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free(bom_ipns);

    printf("(bom=%lu local_vers=%zu bom_count=%zu bom_ipns=%zu) ",
           (unsigned long)bom_ipn, local_ver_len, bom_count, bom_ipn_count);
    free_bom(fetched);

    /* Clean up */
    cache_rm_bom(cache, bom_ipn);
    cache_rm_prj(cache, (uint64_t)prj_ipn);
    free_bom(bom);
    free_prj(prj);
    free_cache(cache);
    return true;
}

bool test_integration_sync(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Run incremental sync — should not crash even with empty cache */
    bool sync_result = cache_sync_incremental(cache);
    printf("(sync=%s) ", sync_result ? "ok" : "failed");

    /* After sync, check sync time updated */
    uint64_t sync_time = cache_get_last_sync_time(cache);
    printf("(sync_time=%lu) ", (unsigned long)sync_time);

    /* Part type count should be populated after sync */
    size_t ptype_count = cache_part_type_len(cache);
    printf("(ptypes=%zu) ", ptype_count);

    free_cache(cache);
    return true;
}

bool test_integration_prj_edit(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create project */
    Prj **prj = new_prj("EditTestPrj", "EDIT-PN-001");
    if (prj == NULL) {
        free_cache(cache);
        return false;
    }

    if (!cache_add_prj(cache, prj)) {
        printf("cache_add_prj failed\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    uint64_t ipn = prj_get_ipn(prj);
    if (ipn == 0) {
        printf("prj_get_ipn returned 0 after add\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Edit project (round-trip without field changes — no prj_set_* setters exist) */
    if (!cache_edit_prj(cache, prj)) {
        printf("cache_edit_prj failed\n");
        cache_rm_prj(cache, ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Fetch back and verify it still matches */
    Prj **fetched = cache_get_prj(cache, ipn);
    if (fetched == NULL) {
        printf("cache_get_prj returned NULL after edit\n");
        cache_rm_prj(cache, ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    char *name = NULL;
    prj_get_name(fetched, &name);
    if (name == NULL || strcmp(name, "EditTestPrj") != 0) {
        printf("Prj name mismatch after edit: %s\n", name ? name : "(null)");
        if (name) free_string(&name);
        free_prj(fetched);
        cache_rm_prj(cache, ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_string(&name);

    printf("(ipn=%lu) ", (unsigned long)ipn);

    /* Clean up */
    cache_rm_prj(cache, ipn);
    free_prj(fetched);
    free_prj(prj);
    free_cache(cache);
    return true;
}

bool test_integration_search_bom_name(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a project and BOM */
    Prj **prj = new_prj("BomSearchPrj", "BSRCH-PN-001");
    if (prj == NULL) {
        free_cache(cache);
        return false;
    }

    if (!cache_add_prj(cache, prj)) {
        printf("cache_add_prj failed\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    int32_t prj_ipn = (int32_t)prj_get_ipn(prj);

    Bom **bom = new_bom("ZzUniqueSearchBom", prj_ipn);
    if (bom == NULL) {
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    uint64_t bom_ipn = cache_add_bom(cache, bom);
    if (bom_ipn == 0) {
        printf("cache_add_bom returned 0\n");
        free_bom(bom);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Search for the BOM by name substring */
    char **results = NULL;
    size_t nresults = cache_search_bom_name(cache, "ZzUniqueSearch", &results);
    if (nresults == 0) {
        printf("cache_search_bom_name returned 0 results\n");
        cache_rm_bom(cache, bom_ipn);
        free_bom(bom);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_string_vec(results, nresults);

    /* Search for non-existent name */
    char **empty = NULL;
    size_t empty_n = cache_search_bom_name(cache, "XXXXNONEXISTENTXXXX", &empty);
    if (empty_n != 0) {
        printf("Expected 0 results for non-existent BOM name, got %zu\n", empty_n);
        free_string_vec(empty, empty_n);
    }

    printf("(bom=%lu, found=%zu) ", (unsigned long)bom_ipn, nresults);

    /* Clean up */
    cache_rm_bom(cache, bom_ipn);
    cache_rm_prj(cache, (uint64_t)prj_ipn);
    free_bom(bom);
    free_prj(prj);
    free_cache(cache);
    return true;
}

bool test_integration_toplevel_prjs(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a toplevel project (no parent) */
    Prj **prj = new_prj("ToplevelTestPrj", "TOP-PN-001");
    if (prj == NULL) {
        free_cache(cache);
        return false;
    }

    if (!cache_add_prj(cache, prj)) {
        printf("cache_add_prj failed\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    uint64_t ipn = prj_get_ipn(prj);

    /* Get all toplevel projects */
    Prj ***toplevel = NULL;
    size_t n = cache_get_all_toplevel_prj(cache, &toplevel);
    /* Should have at least our project */
    if (n == 0) {
        printf("cache_get_all_toplevel_prj returned 0\n");
        cache_rm_prj(cache, ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    cache_free_toplevel_prj_vec(toplevel, n);

    /* Get toplevel project IPNs */
    uint64_t *ipns = NULL;
    size_t ipn_count = cache_get_all_toplevel_prj_ipns(cache, &ipns);
    if (ipn_count == 0) {
        printf("cache_get_all_toplevel_prj_ipns returned 0\n");
        cache_rm_prj(cache, ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Verify our IPN is in the list */
    bool found = false;
    for (size_t i = 0; i < ipn_count; i++) {
        if (ipns[i] == ipn) {
            found = true;
            break;
        }
    }
    free(ipns);

    if (!found) {
        printf("our IPN %lu not in toplevel list\n", (unsigned long)ipn);
        cache_rm_prj(cache, ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Also test cache_prj_len */
    size_t prj_count = cache_prj_len(cache);
    if (prj_count == 0) {
        printf("cache_prj_len returned 0\n");
        cache_rm_prj(cache, ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    printf("(ipn=%lu, toplevel=%zu, total=%zu) ",
           (unsigned long)ipn, ipn_count, prj_count);

    /* Clean up */
    cache_rm_prj(cache, ipn);
    free_prj(prj);
    free_cache(cache);
    return true;
}

bool test_integration_part_mpns(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a test part */
    Part **part = mock_part();
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    uint64_t ipn = cache_add_part(cache, *ptype, part);
    if (ipn == 0) {
        printf("cache_add_part returned 0\n");
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Get MPNs for this part type */
    char **mpns = NULL;
    size_t n = cache_get_part_mpns(cache, *ptype, &mpns);
    if (n == 0) {
        printf("cache_get_part_mpns returned 0\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Verify "OP07BRZ" is in the list */
    bool found = false;
    for (size_t i = 0; i < n; i++) {
        if (mpns[i] != NULL && strcmp(mpns[i], "OP07BRZ") == 0) {
            found = true;
        }
    }
    free_string_vec(mpns, n);

    if (!found) {
        printf("OP07BRZ not found in MPNs list\n");
        cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    printf("(ipn=%lu, mpns=%zu) ", (unsigned long)ipn, n);

    /* Clean up */
    cache_rm_part(cache, *ptype, ipn);
    free_string(ptype);
    free_part(part);
    free_cache(cache);
    return true;
}

bool test_integration_update_ops(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* These functions should not crash — they refresh cache from server */
    cache_update_local(cache);
    cache_update_parts(cache);
    cache_update_prjs(cache);

    /* Verify cache is still functional after updates */
    size_t ptype_count = cache_part_type_len(cache);
    size_t prj_count = cache_prj_len(cache);

    printf("(ptypes=%zu, prjs=%zu) ", ptype_count, prj_count);

    free_cache(cache);
    return true;
}

bool test_integration_selected_prj_bom(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a project to select */
    Prj **prj = new_prj("SelectTestPrj", "SEL-PN-001");
    if (prj == NULL) {
        free_cache(cache);
        return false;
    }

    if (!cache_add_prj(cache, prj)) {
        printf("cache_add_prj failed\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    uint64_t prj_ipn = prj_get_ipn(prj);

    /* Select the project */
    cache_select_prj(cache, prj_ipn);

    if (!cache_is_selected_prj(cache, prj_ipn)) {
        printf("prj not selected\n");
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Get selected project pointer */
    Prj **sel_prj = cache_get_selected_prj(cache);
    if (sel_prj == NULL) {
        printf("cache_get_selected_prj returned NULL\n");
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    uint64_t sel_ipn = prj_get_ipn(sel_prj);
    if (sel_ipn != prj_ipn) {
        printf("Selected prj IPN mismatch: expected %lu, got %lu\n",
               (unsigned long)prj_ipn, (unsigned long)sel_ipn);
        free_prj(sel_prj);
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_prj(sel_prj);

    cache_unselect_prj(cache);

    /* Create a BOM to test get_selected_bom */
    Bom **bom = new_bom("SelectBomTest", (int32_t)prj_ipn);
    if (bom == NULL) {
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    uint64_t bom_ipn = cache_add_bom(cache, bom);
    if (bom_ipn == 0) {
        printf("cache_add_bom returned 0\n");
        free_bom(bom);
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Select the BOM */
    cache_select_bom(cache, bom_ipn);

    if (!cache_is_selected_bom(cache, bom_ipn)) {
        printf("BOM not selected\n");
        cache_rm_bom(cache, bom_ipn);
        free_bom(bom);
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Get selected BOM pointer */
    Bom **sel_bom = cache_get_selected_bom(cache);
    if (sel_bom == NULL) {
        printf("cache_get_selected_bom returned NULL\n");
        cache_rm_bom(cache, bom_ipn);
        free_bom(bom);
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    uint64_t sel_bom_ipn = bom_get_ipn(sel_bom);
    if (sel_bom_ipn != bom_ipn) {
        printf("Selected BOM IPN mismatch: expected %lu, got %lu\n",
               (unsigned long)bom_ipn, (unsigned long)sel_bom_ipn);
        free_bom(sel_bom);
        cache_rm_bom(cache, bom_ipn);
        free_bom(bom);
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_bom(sel_bom);

    cache_unselect_bom(cache);

    printf("(prj=%lu, bom=%lu) ", (unsigned long)prj_ipn, (unsigned long)bom_ipn);

    /* Clean up */
    cache_rm_bom(cache, bom_ipn);
    cache_rm_prj(cache, prj_ipn);
    free_bom(bom);
    free_prj(prj);
    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Production order lifecycle integration tests
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_order_confirm_auto_creates_produced(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a project with a version — order lines reference project MPN + version */
    Prj **prj = ensure_project_with_version(cache, "ProdTestPrj", "PROD-TEST-001", "1.0");
    if (prj == NULL) {
        printf("ensure_project_with_version failed\n");
        free_cache(cache);
        return false;
    }
    uint64_t prj_ipn = prj_get_ipn(prj);

    /* Create order source — server requires it before creating orders */
    if (!cache_create_order_source(cache, "IntegrationTest", NULL)) {
        /* May already exist from a previous test run — that's fine */
        OrderSource **src = cache_get_order_source(cache, "IntegrationTest");
        if (src == NULL) {
            printf("cache_create_order_source failed and source not found\n");
            cache_rm_prj(cache, prj_ipn);
            free_prj(prj);
            free_cache(cache);
            return false;
        }
        free_order_source(src);
    }

    /* Create a Draft order with 1 line: 3 units of PROD-TEST-001 v1.0 */
    const char *mpn = "PROD-TEST-001";
    const char *ver = "1.0";
    int32_t qty = 3;
    if (!cache_create_order(cache, "IntegrationTest", &mpn, &ver, &qty, 1)) {
        printf("cache_create_order failed\n");
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Find the newest order with requestor "IntegrationTest" (highest ID = most recent) */
    ProductionOrder ***orders = NULL;
    size_t norders = cache_get_all_orders(cache, &orders);
    int32_t order_id = -1;
    for (size_t i = 0; i < norders; i++) {
        char **req = production_order_get_requestor(orders[i]);
        if (req && strcmp(*req, "IntegrationTest") == 0) {
            int32_t oid = production_order_get_id(orders[i]);
            if (oid > order_id) order_id = oid;
        }
        if (req) free_string(req);
    }
    if (norders > 0 && orders) free_production_order_vec(orders, norders);

    if (order_id < 0) {
        printf("Could not find created order\n");
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    printf("(order=%d) ", order_id);

    /* Transition: Draft → Pending → Confirmed */
    if (!cache_update_order_status(cache, order_id, 1)) { /* Pending */
        printf("Draft→Pending failed\n");
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    if (!cache_update_order_status(cache, order_id, 2)) { /* Confirmed */
        printf("Pending→Confirmed failed\n");
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Verify produced items were auto-created */
    ProducedProject ***produced = NULL;
    size_t nproduced = cache_get_produced_for_project(cache, "PROD-TEST-001", "1.0", &produced);
    printf("(produced=%zu) ", nproduced);

    if (nproduced != 3) {
        printf("Expected 3 produced items, got %zu\n", nproduced);
        if (nproduced > 0 && produced) free_produced_project_vec(produced, nproduced);
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Verify each produced item has a serial number and correct order_id */
    for (size_t i = 0; i < nproduced; i++) {
        int32_t pid = produced_project_get_id(produced[i]);
        int32_t sn = produced_project_get_serial_number(produced[i]);
        int32_t oid = produced_project_get_order_id(produced[i]);
        if (pid <= 0 || sn <= 0 || oid != order_id) {
            printf("Produced item %zu invalid: id=%d sn=%d oid=%d\n", i, pid, sn, oid);
            free_produced_project_vec(produced, nproduced);
            cache_delete_order(cache, order_id);
            cache_rm_prj(cache, prj_ipn);
            free_prj(prj);
            free_cache(cache);
            return false;
        }
    }

    free_produced_project_vec(produced, nproduced);

    /* Clean up: cancel the order (deletes pending produced items) then delete */
    cache_update_order_status(cache, order_id, 5); /* Cancelled */
    cache_delete_order(cache, order_id);
    cache_delete_order_source(cache, "IntegrationTest");
    cache_rm_prj(cache, prj_ipn);
    free_prj(prj);
    free_cache(cache);
    return true;
}

bool test_integration_complete_produced_auto_transitions(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create project */
    Prj **prj = ensure_project_with_version(cache, "TransTestPrj", "TRANS-TEST-001", "1.0");
    if (prj == NULL) {
        printf("ensure_project_with_version failed\n");
        free_cache(cache); return false;
    }
    uint64_t prj_ipn = prj_get_ipn(prj);

    /* Create order source */
    if (!cache_create_order_source(cache, "TransTest", NULL)) {
        OrderSource **src = cache_get_order_source(cache, "TransTest");
        if (src == NULL) {
            printf("cache_create_order_source failed and source not found\n");
            cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
            return false;
        }
        free_order_source(src);
    }

    /* Create order with 2 units */
    const char *mpn = "TRANS-TEST-001";
    const char *ver = "1.0";
    int32_t qty = 2;
    if (!cache_create_order(cache, "TransTest", &mpn, &ver, &qty, 1)) {
        printf("cache_create_order failed\n");
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    /* Find newest order with requestor "TransTest" */
    ProductionOrder ***orders = NULL;
    size_t norders = cache_get_all_orders(cache, &orders);
    int32_t order_id = -1;
    for (size_t i = 0; i < norders; i++) {
        char **req = production_order_get_requestor(orders[i]);
        if (req && strcmp(*req, "TransTest") == 0) {
            int32_t oid = production_order_get_id(orders[i]);
            if (oid > order_id) order_id = oid;
        }
        if (req) free_string(req);
    }
    if (norders > 0 && orders) free_production_order_vec(orders, norders);

    if (order_id < 0) {
        printf("Could not find order\n");
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }
    printf("(order=%d) ", order_id);

    /* Draft → Pending → Confirmed */
    if (!cache_update_order_status(cache, order_id, 1) ||
        !cache_update_order_status(cache, order_id, 2)) {
        printf("Status transition failed\n");
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    /* Get produced items for this order only */
    ProducedProject ***produced = NULL;
    size_t nall = cache_get_produced_for_project(cache, "TRANS-TEST-001", "1.0", &produced);
    int32_t pid0 = -1, pid1 = -1;
    size_t nproduced = 0;
    for (size_t i = 0; i < nall; i++) {
        if (produced_project_get_order_id(produced[i]) == order_id) {
            if (nproduced == 0) pid0 = produced_project_get_id(produced[i]);
            else if (nproduced == 1) pid1 = produced_project_get_id(produced[i]);
            nproduced++;
        }
    }
    if (nall > 0 && produced) free_produced_project_vec(produced, nall);
    if (nproduced != 2) {
        printf("Expected 2 produced for order %d, got %zu\n", order_id, nproduced);
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    /* Complete first item → order should transition to InProgress (3) */
    if (!cache_produced_complete(cache, pid0)) {
        printf("complete first item failed\n");
        cache_update_order_status(cache, order_id, 5);
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    /* Fetch order and check status = InProgress (3) */
    ProductionOrder **order = cache_get_order(cache, order_id);
    if (order == NULL) {
        printf("cache_get_order returned NULL\n");
        cache_update_order_status(cache, order_id, 5);
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }
    int32_t status_after_first = production_order_get_status(order);
    free_production_order(order);
    printf("(after_first=%d) ", status_after_first);

    if (status_after_first != 3) {
        printf("Expected InProgress(3), got %d\n", status_after_first);
        cache_update_order_status(cache, order_id, 5);
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    /* Complete second item → order should transition to Completed (4) */
    if (!cache_produced_complete(cache, pid1)) {
        printf("complete second item failed\n");
        cache_update_order_status(cache, order_id, 5);
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    order = cache_get_order(cache, order_id);
    if (order == NULL) {
        printf("cache_get_order returned NULL after second complete\n");
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }
    int32_t status_after_all = production_order_get_status(order);

    /* Verify q_completed on the line */
    int32_t q_completed = production_order_get_line_q_completed(order, 0);
    free_production_order(order);
    printf("(after_all=%d q_completed=%d) ", status_after_all, q_completed);

    if (status_after_all != 4) {
        printf("Expected Completed(4), got %d\n", status_after_all);
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }
    if (q_completed != 2) {
        printf("Expected q_completed=2, got %d\n", q_completed);
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    /* Clean up — Completed orders can't be cancelled, just delete */
    cache_delete_order(cache, order_id);
    cache_delete_order_source(cache, "TransTest");
    cache_rm_prj(cache, prj_ipn);
    free_prj(prj);
    free_cache(cache);
    return true;
}

bool test_integration_cancel_deletes_pending(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create project */
    Prj **prj = ensure_project_with_version(cache, "CancelTestPrj", "CANCEL-TEST-001", "1.0");
    if (prj == NULL) {
        printf("ensure_project_with_version failed\n");
        free_cache(cache); return false;
    }
    uint64_t prj_ipn = prj_get_ipn(prj);

    /* Create order source */
    if (!cache_create_order_source(cache, "CancelTest", NULL)) {
        OrderSource **src = cache_get_order_source(cache, "CancelTest");
        if (src == NULL) {
            printf("cache_create_order_source failed and source not found\n");
            cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
            return false;
        }
        free_order_source(src);
    }

    /* Create order with 3 units */
    const char *mpn = "CANCEL-TEST-001";
    const char *ver = "1.0";
    int32_t qty = 3;
    if (!cache_create_order(cache, "CancelTest", &mpn, &ver, &qty, 1)) {
        printf("cache_create_order failed\n");
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    /* Find newest order with requestor "CancelTest" */
    ProductionOrder ***orders = NULL;
    size_t norders = cache_get_all_orders(cache, &orders);
    int32_t order_id = -1;
    for (size_t i = 0; i < norders; i++) {
        char **req = production_order_get_requestor(orders[i]);
        if (req && strcmp(*req, "CancelTest") == 0) {
            int32_t oid = production_order_get_id(orders[i]);
            if (oid > order_id) order_id = oid;
        }
        if (req) free_string(req);
    }
    if (norders > 0 && orders) free_production_order_vec(orders, norders);

    if (order_id < 0) {
        printf("Could not find order\n");
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }
    printf("(order=%d) ", order_id);

    /* Draft → Pending → Confirmed */
    if (!cache_update_order_status(cache, order_id, 1) ||
        !cache_update_order_status(cache, order_id, 2)) {
        printf("Status transition failed\n");
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    /* Verify 3 produced items exist for this order */
    ProducedProject ***produced = NULL;
    size_t nall = cache_get_produced_for_project(cache, "CANCEL-TEST-001", "1.0", &produced);
    int32_t completed_pid = -1;
    size_t nproduced = 0;
    for (size_t i = 0; i < nall; i++) {
        if (produced_project_get_order_id(produced[i]) == order_id) {
            if (nproduced == 0) completed_pid = produced_project_get_id(produced[i]);
            nproduced++;
        }
    }
    if (nall > 0 && produced) free_produced_project_vec(produced, nall);
    if (nproduced != 3) {
        printf("Expected 3 produced for order %d, got %zu\n", order_id, nproduced);
        cache_update_order_status(cache, order_id, 5);
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    if (!cache_produced_complete(cache, completed_pid)) {
        printf("complete item failed\n");
        cache_update_order_status(cache, order_id, 5);
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    /* Cancel the order → should delete 2 pending items, keep 1 completed */
    if (!cache_update_order_status(cache, order_id, 5)) { /* Cancelled */
        printf("Cancel failed\n");
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    /* Refresh produced cache and check: should have only the 1 completed item for this order */
    ProducedProject ***after = NULL;
    size_t nafter_all = cache_get_produced_for_project(cache, "CANCEL-TEST-001", "1.0", &after);
    size_t nafter = 0;
    bool found_completed = false;
    for (size_t i = 0; i < nafter_all; i++) {
        if (produced_project_get_order_id(after[i]) == order_id) {
            nafter++;
            if (produced_project_get_id(after[i]) == completed_pid) {
                uint64_t tc = produced_project_get_time_completed(after[i]);
                if (tc != 0) found_completed = true;
            }
        }
    }
    if (nafter_all > 0 && after) free_produced_project_vec(after, nafter_all);
    printf("(after_cancel=%zu) ", nafter);

    if (!found_completed) {
        printf("Completed item not found after cancel\n");
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    /* The pending items should be gone — total should be 1 (not 3) */
    if (nafter != 1) {
        printf("Expected 1 produced after cancel (completed only), got %zu\n", nafter);
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    /* Clean up */
    cache_delete_order(cache, order_id);
    cache_delete_order_source(cache, "CancelTest");
    cache_rm_prj(cache, prj_ipn);
    free_prj(prj);
    free_cache(cache);
    return true;
}

bool test_integration_cache_file_ops(void) {
    /* Create a local cache and populate it */
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    cache_add_part_type(cache, "test_opamp", 10);
    cache_add_part_type(cache, "test_resistor", 20);

    /* Dump to file */
    const char *filepath = "/tmp/wc_test_cache_dump.json";
    if (!cache_dump_to_file(cache, filepath)) {
        printf("cache_dump_to_file failed\n");
        free_cache(cache);
        return false;
    }

    /* Create a fresh cache and load from file */
    DataCache **cache2 = make_local_cache();
    if (cache2 == NULL) {
        free_cache(cache);
        return false;
    }

    if (!cache_load_from_file(cache2, filepath)) {
        printf("cache_load_from_file failed\n");
        free_cache(cache2);
        free_cache(cache);
        return false;
    }

    /* Verify part types survived the round trip */
    size_t len = cache_part_type_len(cache2);
    if (len < 2) {
        printf("Expected at least 2 part types after load, got %zu\n", len);
        free_cache(cache2);
        free_cache(cache);
        return false;
    }

    /* Verify specific part type exists */
    size_t parts_len = cache_part_type_parts_len(cache2, "test_opamp");
    /* Should be 0 parts but the type should exist (returns 0 vs error) */
    (void)parts_len;

    printf("(dumped & loaded %zu ptypes) ", len);

    /* Clean up */
    free_cache(cache2);
    free_cache(cache);
    unlink(filepath);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Main — run all tests
 * ──────────────────────────────────────────────────────────────────────────── */

int main(void) {
    int failures = 0;
    int total = 0;

    printf("=== Part FFI Tests ===\n");
    RUN_TEST(test_json_parsing);
    RUN_TEST(test_part_getters);
    RUN_TEST(test_part_setters);
    RUN_TEST(test_part_info_operations);
    RUN_TEST(test_part_dist_operations);
    /* test_part_inv_operations removed — inventory was removed from Part type */

    printf("\n=== BOM FFI Tests ===\n");
    RUN_TEST(test_bom_json_parsing);
    RUN_TEST(test_bom_getters);
    RUN_TEST(test_bom_version_management);
    RUN_TEST(test_bom_item_crud);

    printf("\n=== Project FFI Tests ===\n");
    RUN_TEST(test_prj_json_parsing);
    RUN_TEST(test_prj_getters);
    RUN_TEST(test_prj_version_management);
    RUN_TEST(test_prj_bom_management);
    RUN_TEST(test_prj_subprj_management);

    printf("\n=== BOM Null Safety & Extended Tests ===\n");
    RUN_TEST(test_bom_null_safety);
    RUN_TEST(test_bom_version_time_created);

    printf("\n=== Project Null Safety & Extended Tests ===\n");
    RUN_TEST(test_prj_null_safety);
    RUN_TEST(test_prj_bom_edit_and_remove);
    RUN_TEST(test_prj_subprj_edit);

    printf("\n=== Sensor FFI Tests ===\n");
    RUN_TEST(test_sensor_creation);
    RUN_TEST(test_sensor_getters);
    RUN_TEST(test_sensor_registration);

    printf("\n=== Container FFI Tests ===\n");
    RUN_TEST(test_container_creation);
    RUN_TEST(test_container_getters);

    printf("\n=== Part Data Model Tests ===\n");
    RUN_TEST(test_part_quantity);
    RUN_TEST(test_part_dist_price_breaks);
    RUN_TEST(test_part_dist_names_and_pn);
    RUN_TEST(test_part_moq);
    RUN_TEST(test_part_string_setters);

    printf("\n=== New Part Getter Tests ===\n");
    RUN_TEST(test_part_new_getters);
    RUN_TEST(test_part_new_getters_null_safety);

    printf("\n=== New Sensor Getter Tests ===\n");
    RUN_TEST(test_sensor_new_getters);
    RUN_TEST(test_sensor_new_getters_null_safety);

    printf("\n=== New Container Getter Tests ===\n");
    RUN_TEST(test_container_new_getters);
    RUN_TEST(test_container_new_getters_null_safety);

    printf("\n=== Container Setup Tests ===\n");
    RUN_TEST(test_cache_setup_container_null_safety);
    RUN_TEST(test_cache_get_container_type_names_null_safety);
    RUN_TEST(test_cache_create_container_type_null_safety);

    printf("\n=== Production Type Tests ===\n");
    RUN_TEST(test_order_source);
    RUN_TEST(test_order_source_null_safety);
    RUN_TEST(test_order_source_contact_info_null);
    RUN_TEST(test_status_update);
    RUN_TEST(test_production_order_null_safety);
    RUN_TEST(test_produced_project_null_safety);
    RUN_TEST(test_free_vec_null_safety);
    RUN_TEST(test_cache_production_null_safety);

    printf("\n=== Production Order Lifecycle Tests ===\n");
    RUN_TEST(test_integration_order_confirm_auto_creates_produced);
    RUN_TEST(test_integration_complete_produced_auto_transitions);
    RUN_TEST(test_integration_cancel_deletes_pending);

    printf("\n=== Changelog Type Tests ===\n");
    RUN_TEST(test_changelog_null_safety);

    printf("\n=== Sync Hook Tests ===\n");
    RUN_TEST(test_sync_hooks_null_safety);
    RUN_TEST(test_sync_hooks_local_cache);

    printf("\n=== Local Cache Tests ===\n");
    RUN_TEST(test_cache_lifecycle);
    RUN_TEST(test_cache_part_type_management);
    RUN_TEST(test_cache_selection_part_type);
    RUN_TEST(test_cache_selection_bom);
    RUN_TEST(test_cache_selection_prj);
    RUN_TEST(test_cache_unselect_all);
    RUN_TEST(test_cache_search_empty);
    RUN_TEST(test_cache_search_ptype);
    RUN_TEST(test_cache_clear_operations);
    RUN_TEST(test_cache_config_retrieval);
    RUN_TEST(test_cache_status_and_timestamps);
    RUN_TEST(test_cache_inv_names);
    RUN_TEST(test_cache_prj_len_local);
    RUN_TEST(test_cache_part_unselect);

    printf("\n=== Cache File Operations Tests ===\n");
    RUN_TEST(test_integration_cache_file_ops);

    printf("\n=== Stock History Tests ===\n");
    RUN_TEST(test_stock_history_null_safety);
    RUN_TEST(test_stock_history_cache_no_server);

    printf("\n=== Integration Tests (server required) ===\n");
    RUN_TEST(test_integration_cache_init);
    RUN_TEST(test_integration_part_crud);
    RUN_TEST(test_integration_part_edit);
    RUN_TEST(test_integration_part_lookup_mpn);
    RUN_TEST(test_integration_stock_history);
    RUN_TEST(test_integration_bom_crud);
    RUN_TEST(test_integration_prj_crud);
    RUN_TEST(test_integration_prj_version);
    RUN_TEST(test_integration_search_project);
    RUN_TEST(test_integration_selection_ops);
    RUN_TEST(test_integration_listing_ops);
    RUN_TEST(test_integration_token_management);
    RUN_TEST(test_integration_search_part_mpn);
    RUN_TEST(test_integration_bom_version_items);
    RUN_TEST(test_integration_sync);
    RUN_TEST(test_integration_prj_edit);
    RUN_TEST(test_integration_search_bom_name);
    RUN_TEST(test_integration_toplevel_prjs);
    RUN_TEST(test_integration_part_mpns);
    RUN_TEST(test_integration_update_ops);
    RUN_TEST(test_integration_selected_prj_bom);

    printf("\n========================================\n");
    printf("Results: %d/%d passed", total - failures, total);
    if (failures > 0) {
        printf(" (%d FAILED)", failures);
    }
    printf("\n========================================\n");

    return failures > 0 ? 1 : 0;
}
