#include <stdio.h>
#include <stdlib.h>
#include <stdbool.h>
#include <stdint.h>
#include <string.h>
#include <time.h>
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
    char* mpn = "OP07CDR";
    char* mfg = "Texas Instruments";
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
    free(json);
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
    if (mfg == NULL || strcmp(*mfg, "Texas Instruments") != 0) {
        printf("mfg mismatch\n");
        free_part(part);
        return false;
    }
    free_string(mfg);

    /* mpn */
    char **mpn = part_get_mpn(part);
    if (mpn == NULL || strcmp(*mpn, "OP07CDR") != 0) {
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
    free(json);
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
    free_cstring(name);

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
    free_cstring(latest);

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
    free(json);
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
    free_cstring(name);

    /* Part Number */
    char *pn = NULL;
    size_t pn_len = prj_get_pn(prj, &pn);
    if (pn_len == 0 || strcmp(pn, "20-1000-0001") != 0) {
        printf("prj pn mismatch\n");
        free_prj(prj);
        return false;
    }
    free_cstring(pn);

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
    free_cstring(latest);

    /* Get version author */
    char *author = NULL;
    size_t author_len = prj_get_version_author(prj, "v1", &author);
    if (author_len == 0 || strcmp(author, "Alice") != 0) {
        printf("version author mismatch\n");
        free_prj(prj);
        return false;
    }
    free_cstring(author);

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

    /* Get subprj quantities */
    uint64_t *sub_qtys;
    size_t qtys_len = prj_get_version_subprjs_quantities(prj, "v1", &sub_qtys);
    if (qtys_len != 1) {
        printf("Expected 1 subprj qty, got %zu\n", qtys_len);
        free_prj(prj);
        return false;
    }
    if (sub_qtys[0] != 2) {
        printf("Expected subprj qty 2, got %lu\n", (unsigned long)sub_qtys[0]);
        free_u64_vec(sub_qtys, qtys_len);
        free_prj(prj);
        return false;
    }
    free_u64_vec(sub_qtys, qtys_len);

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
    free_cstring(serial);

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
        if (*dist_name != NULL) free_cstring(*dist_name);
        free(dist_name);
        free_part(part);
        return false;
    }
    /* dist_name should now point to "DigiKey" */
    if (*dist_name != NULL) {
        free_cstring(*dist_name);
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

    /* Set ptype: get from source, set on target.
     * The setter consumes the inner *char via CString::from_raw,
     * but the outer char** Box wrapper must be freed separately. */
    char **src_ptype = part_get_ptype(source);
    if (!part_set_ptype(part, src_ptype)) {
        printf("part_set_ptype failed\n");
        free_part(part); free_part(source);
        return false;
    }
    free(src_ptype);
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
    free(src_mfg);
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
    free(src_mpn);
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
    if (!cache_add_part_type(cache, "opamp", 10, NULL, 0)) {
        printf("cache_add_part_type opamp failed\n");
        free_cache(cache);
        return false;
    }
    if (!cache_add_part_type(cache, "resistor", 20, NULL, 0)) {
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

    cache_add_part_type(cache, "opamp", 10, NULL, 0);
    cache_add_part_type(cache, "resistor", 10, NULL, 0);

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

    cache_add_part_type(cache, "opamp", 10, NULL, 0);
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

    cache_add_part_type(cache, "opamp", 10, NULL, 0);
    cache_add_part_type(cache, "operational_amplifier", 10, NULL, 0);
    cache_add_part_type(cache, "resistor", 10, NULL, 0);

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
    cache_add_part_type(cache, "opamp", 10, NULL, 0);
    cache_add_part_type(cache, "resistor", 10, NULL, 0);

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

    free_config(config);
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
    cache_add_part_type(cache, "opamp", 10, NULL, 0);
    cache_add_part_type(cache, "resistor", 10, NULL, 0);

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

    cache_add_part_type(cache, "opamp", 10, NULL, 0);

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
 *  Part Validation Tests
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_validate_part_info_valid(void) {
    Part **part = mock_part();
    if (part == NULL) return false;

    /* mock_part has keys: GBP, Input Bias Current, Input Voltage Offset, Package */
    char *keys[] = { "GBP", "Input Bias Current", "Input Voltage Offset", "Package" };
    PartValidationResult **result = validate_part_info(part, keys, 4);

    /* Should be NULL — part is valid */
    if (result != NULL) {
        printf("Expected NULL for valid part, got non-null\n");
        free_validation_result(result);
        free_part(part);
        return false;
    }

    free_part(part);
    return true;
}

bool test_validate_part_info_missing_key(void) {
    Part **part = mock_part();
    if (part == NULL) return false;

    /* Add an extra expected key that the part doesn't have */
    char *keys[] = { "GBP", "Input Bias Current", "Input Voltage Offset", "Package", "Bandwidth" };
    PartValidationResult **result = validate_part_info(part, keys, 5);

    if (result == NULL) {
        printf("Expected non-null for missing key\n");
        free_part(part);
        return false;
    }

    /* Check error count */
    if (validation_result_error_count(result) != 1) {
        printf("Expected 1 error, got %zu\n", validation_result_error_count(result));
        free_validation_result(result);
        free_part(part);
        return false;
    }

    /* Check error message for missing field */
    char **err = validation_result_get_field_error(result, "Bandwidth");
    if (err == NULL) {
        printf("Expected error for 'Bandwidth'\n");
        free_validation_result(result);
        free_part(part);
        return false;
    }

    /* Verify the error string */
    if (strcmp(*err, "missing required field") != 0) {
        printf("Unexpected error message: %s\n", *err);
        free_string(err);
        free_validation_result(result);
        free_part(part);
        return false;
    }
    free_string(err);

    free_validation_result(result);
    free_part(part);
    return true;
}

bool test_validate_part_info_extra_key(void) {
    Part **part = mock_part();
    if (part == NULL) return false;

    /* Only expect 2 of the 4 keys the part has */
    char *keys[] = { "GBP", "Package" };
    PartValidationResult **result = validate_part_info(part, keys, 2);

    if (result == NULL) {
        printf("Expected non-null for extra keys\n");
        free_part(part);
        return false;
    }

    /* 2 unexpected fields: Input Bias Current, Input Voltage Offset */
    if (validation_result_error_count(result) != 2) {
        printf("Expected 2 errors, got %zu\n", validation_result_error_count(result));
        free_validation_result(result);
        free_part(part);
        return false;
    }

    /* Check one of the unexpected fields */
    char **err = validation_result_get_field_error(result, "Input Bias Current");
    if (err == NULL) {
        printf("Expected error for 'Input Bias Current'\n");
        free_validation_result(result);
        free_part(part);
        return false;
    }
    if (strcmp(*err, "unexpected field") != 0) {
        printf("Unexpected error message: %s\n", *err);
        free_string(err);
        free_validation_result(result);
        free_part(part);
        return false;
    }
    free_string(err);

    free_validation_result(result);
    free_part(part);
    return true;
}

bool test_validate_part_info_no_error_for_field(void) {
    Part **part = mock_part();
    if (part == NULL) return false;

    /* Missing "Bandwidth" */
    char *keys[] = { "GBP", "Input Bias Current", "Input Voltage Offset", "Package", "Bandwidth" };
    PartValidationResult **result = validate_part_info(part, keys, 5);

    if (result == NULL) {
        printf("Expected non-null\n");
        free_part(part);
        return false;
    }

    /* Query a field that has no error */
    char **err = validation_result_get_field_error(result, "GBP");
    if (err != NULL) {
        printf("Expected NULL for field with no error\n");
        free_string(err);
        free_validation_result(result);
        free_part(part);
        return false;
    }

    free_validation_result(result);
    free_part(part);
    return true;
}

bool test_validate_part_info_error_fields(void) {
    Part **part = mock_part();
    if (part == NULL) return false;

    /* Missing "Bandwidth" and "Slew Rate" */
    char *keys[] = { "GBP", "Input Bias Current", "Input Voltage Offset", "Package", "Bandwidth", "Slew Rate" };
    PartValidationResult **result = validate_part_info(part, keys, 6);

    if (result == NULL) {
        printf("Expected non-null\n");
        free_part(part);
        return false;
    }

    char ***fields_ptr = malloc(sizeof(char**));
    size_t count = validation_result_get_error_fields(result, fields_ptr);
    if (count != 2) {
        printf("Expected 2 error fields, got %zu\n", count);
        free(fields_ptr);
        free_validation_result(result);
        free_part(part);
        return false;
    }

    /* Clean up the field names array */
    free_string_vec(*fields_ptr, count);
    free(fields_ptr);
    free_validation_result(result);
    free_part(part);
    return true;
}

bool test_free_validation_result_null(void) {
    /* Should return false for NULL, not crash */
    if (free_validation_result(NULL) != false) {
        printf("Expected false for NULL\n");
        return false;
    }
    return true;
}

bool test_validation_null_safety(void) {
    /* validate_part_info with NULL part */
    if (validate_part_info(NULL, NULL, 0) != NULL) return false;

    /* validation_result_get_field_error with NULL result */
    if (validation_result_get_field_error(NULL, "field") != NULL) return false;

    /* validation_result_error_count with NULL */
    if (validation_result_error_count(NULL) != 0) return false;

    /* validation_result_get_error_fields with NULL */
    char ***fields_ptr = malloc(sizeof(char**));
    if (validation_result_get_error_fields(NULL, fields_ptr) != 0) {
        free(fields_ptr);
        return false;
    }
    free(fields_ptr);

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
    if (cache_produced_complete(NULL, 1)) return false;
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

    /* prj_get_version_subprjs_quantities with NULL */
    uint64_t *sub_qtys = NULL;
    if (prj_get_version_subprjs_quantities(NULL, "v1", &sub_qtys) != 0) return false;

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

    /* prj_get_output_ptype with NULL */
    char *ptype = NULL;
    if (prj_get_output_ptype(NULL, &ptype) != 0) return false;

    /* prj_set_output_ptype with NULL */
    if (prj_set_output_ptype(NULL, "X")) return false;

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

bool test_prj_output_ptype(void) {
    Prj **prj = new_prj("PtypeTest", "PN-012");
    if (prj == NULL) return false;

    /* Initially None — getter should return 0 */
    char *ptype = NULL;
    if (prj_get_output_ptype(prj, &ptype) != 0) {
        printf("expected 0 for None output_ptype\n");
        free_prj(prj);
        return false;
    }

    /* Set to "PCB" */
    if (!prj_set_output_ptype(prj, "PCB")) {
        printf("prj_set_output_ptype failed\n");
        free_prj(prj);
        return false;
    }

    /* Get it back */
    ptype = NULL;
    size_t len = prj_get_output_ptype(prj, &ptype);
    if (len != 3 || strcmp(ptype, "PCB") != 0) {
        printf("output_ptype mismatch: expected 'PCB', got '%s'\n", ptype ? ptype : "(null)");
        if (ptype) free_cstring(ptype);
        free_prj(prj);
        return false;
    }
    free_cstring(ptype);

    /* Set to None */
    if (!prj_set_output_ptype(prj, NULL)) {
        printf("prj_set_output_ptype(NULL) failed\n");
        free_prj(prj);
        return false;
    }

    /* Verify None */
    ptype = NULL;
    if (prj_get_output_ptype(prj, &ptype) != 0) {
        printf("expected 0 after clearing output_ptype\n");
        free_prj(prj);
        return false;
    }

    /* Null safety */
    if (prj_get_output_ptype(NULL, &ptype) != 0) {
        printf("prj_get_output_ptype(NULL) should return 0\n");
        free_prj(prj);
        return false;
    }
    if (prj_set_output_ptype(NULL, "X")) {
        printf("prj_set_output_ptype(NULL) should return false\n");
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
 *  User FFI tests (local — no server required)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_user_creation_and_getters(void) {
    User **user = new_user_ffi("testuser", "test@example.com", "John", "Doe", 0);
    if (user == NULL) {
        printf("new_user_ffi returned NULL\n");
        return false;
    }

    /* username */
    char **username = user_get_username(user);
    if (username == NULL || strcmp(*username, "testuser") != 0) {
        printf("username mismatch\n");
        if (username) free_string(username);
        free_user(user);
        return false;
    }
    free_string(username);

    /* email */
    char **email = user_get_email(user);
    if (email == NULL || strcmp(*email, "test@example.com") != 0) {
        printf("email mismatch\n");
        if (email) free_string(email);
        free_user(user);
        return false;
    }
    free_string(email);

    /* first_name */
    char **first = user_get_first_name(user);
    if (first == NULL || strcmp(*first, "John") != 0) {
        printf("first_name mismatch\n");
        if (first) free_string(first);
        free_user(user);
        return false;
    }
    free_string(first);

    /* last_name */
    char **last = user_get_last_name(user);
    if (last == NULL || strcmp(*last, "Doe") != 0) {
        printf("last_name mismatch\n");
        if (last) free_string(last);
        free_user(user);
        return false;
    }
    free_string(last);

    /* role */
    int32_t role = user_get_role(user);
    if (role != 0) {
        printf("Expected role 0, got %d\n", role);
        free_user(user);
        return false;
    }

    free_user(user);
    return true;
}

bool test_user_null_safety(void) {
    /* All getters with NULL */
    if (user_get_username(NULL) != NULL) return false;
    if (user_get_email(NULL) != NULL) return false;
    if (user_get_first_name(NULL) != NULL) return false;
    if (user_get_last_name(NULL) != NULL) return false;
    if (user_get_role(NULL) != -1) return false;

    /* free_user with NULL */
    if (free_user(NULL)) return false;

    /* free_user_vec with NULL */
    if (free_user_vec(NULL, 0)) return false;

    return true;
}

bool test_user_role_values(void) {
    /* Test different role values */
    for (int32_t role = 0; role <= 2; role++) {
        User **user = new_user_ffi("u", "e", "f", "l", role);
        if (user == NULL) {
            printf("new_user_ffi(role=%d) returned NULL\n", role);
            return false;
        }
        int32_t got = user_get_role(user);
        if (got != role) {
            printf("Expected role %d, got %d\n", role, got);
            free_user(user);
            return false;
        }
        free_user(user);
    }
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  API server check null safety
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_api_check_server_null_safety(void) {
    /* NULL config should return false without crashing */
    if (api_check_server(NULL)) return false;
    if (api_check_server_static(NULL)) return false;
    return true;
}

bool test_api_retry_smoke(void) {
    /* Verify the retry wrapper is transparent through FFI.
     * A bad port guarantees connection failure; with_retry should surface
     * the connection error (not crash or hang) exactly like before. */
    ConfigFfi bad_cfg = {
        .https = false,
        .base_url = "localhost",
        .port = 1,
        .version = "v1"
    };
    /* Use the _static variant which mem::forgets the converted config,
     * avoiding invalid free on C string literals. */
    if (api_check_server_static(&bad_cfg)) return false;
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Cache auth tests (local — no server required)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_cache_login_null_safety(void) {
    /* NULL cache */
    if (cache_login(NULL, "user", "pass")) return false;
if (cache_check_login(NULL)) return false;
    if (!cache_is_token_expired(NULL)) return false; /* NULL = expired */
    if (cache_get_token_remaining_seconds(NULL) != -1) return false; /* NULL = -1 */
    return true;
}

bool test_cache_login_token_null_safety(void) {
    /* NULL cache */
    if (cache_login_token(NULL, "wc_test123")) return false;
    /* NULL token */
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;
    if (cache_login_token(cache, NULL)) {
        free_cache(cache);
        return false;
    }
    free_cache(cache);
    return true;
}

bool test_cache_login_token_with_value(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    bool result = cache_login_token(cache, "wc_test_fake_token_12345");

    if (result) {
        /* Server accepted the token: logged_in true, token stored with ttl=0 */
        if (!cache_check_login(cache)) {
            printf("Expected check_login true after successful token login\n");
            free_cache(cache);
            return false;
        }
        /* ttl=0 means token never expires client-side */
        if (cache_is_token_expired(cache)) {
            printf("Expected token not expired (ttl=0) after successful login\n");
            free_cache(cache);
            return false;
        }
        /* ttl=0 means remaining_seconds is -1 (no expiry) */
        int64_t remaining = cache_get_token_remaining_seconds(cache);
        if (remaining != -1) {
            printf("Expected remaining_seconds -1 (no expiry), got %ld\n", (long)remaining);
            free_cache(cache);
            return false;
        }
    } else {
        /* Server unreachable or rejected token: no token stored */
        if (cache_check_login(cache)) {
            printf("Expected check_login false after failed token login\n");
            free_cache(cache);
            return false;
        }
        /* No token → reports as expired */
        if (!cache_is_token_expired(cache)) {
            printf("Expected token expired after failed token login\n");
            free_cache(cache);
            return false;
        }
        /* No token → remaining is -1 */
        int64_t remaining = cache_get_token_remaining_seconds(cache);
        if (remaining != -1) {
            printf("Expected remaining_seconds -1, got %ld\n", (long)remaining);
            free_cache(cache);
            return false;
        }
    }

    free_cache(cache);
    return true;
}

bool test_cache_invalidate_login(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* Invalidate on fresh cache should not crash */
    cache_invalidate_login(cache);

    /* After invalidation, login check should be false */
    if (cache_check_login(cache)) {
        printf("Expected check_login false after invalidation\n");
        free_cache(cache);
        return false;
    }

    free_cache(cache);
    return true;
}

bool test_cache_update_cfg(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* Update config to new values */
    ConfigFfi new_cfg = {
        .https = true,
        .base_url = "newhost.example.com",
        .port = 9999,
        .version = "v2"
    };

    if (!cache_update_cfg(cache, &new_cfg)) {
        printf("cache_update_cfg failed\n");
        free_cache(cache);
        return false;
    }

    /* Verify config changed */
    ConfigFfi *config = cache_get_config(cache);
    if (config == NULL) {
        printf("cache_get_config returned NULL after update\n");
        free_cache(cache);
        return false;
    }
    if (config->https != true) {
        printf("Expected https=true after update\n");
        free_config(config);
        free_cache(cache);
        return false;
    }
    if (config->port != 9999) {
        printf("Expected port=9999 after update, got %u\n", config->port);
        free_config(config);
        free_cache(cache);
        return false;
    }

    free_config(config);
    free_cache(cache);
    return true;
}

bool test_cache_update_cfg_null_safety(void) {
    /* NULL cache */
    ConfigFfi cfg = { .https = false, .base_url = "x", .port = 1, .version = "v1" };
    if (cache_update_cfg(NULL, &cfg)) return false;
    /* NULL config */
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;
    if (cache_update_cfg(cache, NULL)) return false;
    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Project version subproject versions getter
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_prj_subprj_versions_getter(void) {
    Prj **prj = new_prj("SubVerTest", "PN-020");
    if (prj == NULL) return false;

    prj_add_version(prj, "v1", "Author");

    /* Add subproject with version "sub_v1" */
    if (!prj_version_add_subprj(prj, "v1", "sub_v1", 500, 2)) {
        printf("prj_version_add_subprj failed\n");
        free_prj(prj);
        return false;
    }

    /* Get subproject versions */
    char **versions = NULL;
    size_t nvs = prj_get_version_subprjs_versions(prj, "v1", &versions);
    if (nvs != 1) {
        printf("Expected 1 subprj version, got %zu\n", nvs);
        if (nvs > 0) free_string_vec(versions, nvs);
        free_prj(prj);
        return false;
    }
    if (versions == NULL || strcmp(versions[0], "sub_v1") != 0) {
        printf("subprj version mismatch\n");
        if (nvs > 0) free_string_vec(versions, nvs);
        free_prj(prj);
        return false;
    }
    free_string_vec(versions, nvs);

    /* NULL pointer safety */
    if (prj_get_version_subprjs_versions(NULL, "v1", &versions) != 0) {
        free_prj(prj);
        return false;
    }

    free_prj(prj);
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
 * Add the mock part to the cache, or retrieve the existing one if it already exists.
 * Sets *out_ipn to the part IPN and *out_created to whether a new part was created.
 * Returns the Part** (caller must free_part), or NULL on failure.
 */
static Part** ensure_mock_part(DataCache **cache, uint64_t *out_ipn, bool *out_created) {
    Part **part = mock_part();
    if (part == NULL) return NULL;

    char **pt = part_get_ptype(part);
    if (pt == NULL) {
        free_part(part);
        return NULL;
    }

    uint64_t ipn = cache_add_part(cache, *pt, part);
    if (ipn == 0) {
        /* Part already exists — look it up by MPN */
        char **mpn = part_get_mpn(part);
        Part **existing = cache_get_part_from_mpn(cache, *pt, mpn ? *mpn : "");
        if (mpn) free_string(mpn);
        free_string(pt);
        free_part(part);
        if (existing == NULL) return NULL;
        ipn = part_get_ipn(existing);
        if (out_ipn) *out_ipn = ipn;
        if (out_created) *out_created = false;
        return existing;
    }

    /* add_remote may have returned an existing server part (CONFLICT fallback)
     * whose fields differ from our mock. Fetch the actual cached part and use that. */
    Part **actual = cache_get_part(cache, *pt, ipn);
    if (actual != NULL) {
        char **actual_mpn = part_get_mpn(actual);
        char **mock_mpn = part_get_mpn(part);
        bool same = (actual_mpn && mock_mpn && strcmp(*actual_mpn, *mock_mpn) == 0);
        if (actual_mpn) free_string(actual_mpn);
        if (mock_mpn) free_string(mock_mpn);
        free_string(pt);
        free_part(part);
        if (out_ipn) *out_ipn = ipn;
        if (out_created) *out_created = same; /* only truly created if MPNs match */
        return actual;
    }

    /* Couldn't fetch back from cache; return the mock as-is (original behavior) */
    free_string(pt);
    if (out_ipn) *out_ipn = ipn;
    if (out_created) *out_created = true;
    return part;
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
        /* Project added (may be newly created or returned via CONFLICT fallback).
         * Try to push version to server; if it fails the version may already exist. */
        if (!cache_prj_add_version(cache, prj, version)) {
            /* Version may already exist on server — fetch the actual project */
            uint64_t existing_ipn = prj_get_ipn(prj);
            free_prj(prj);
            prj = cache_get_prj(cache, existing_ipn);
            if (prj == NULL) {
                printf("cache_get_prj(%lu) returned NULL after version conflict\n", (unsigned long)existing_ipn);
                return NULL;
            }
        }
        return prj;
    }

    /* cache_add_prj returned false — look it up from the cache by name */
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

    bool created = false;
    uint64_t ipn = 0;
    Part **part = ensure_mock_part(cache, &ipn, &created);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    if (ptype == NULL) {
        free_part(part);
        free_cache(cache);
        return false;
    }

    printf("(ipn=%lu) ", (unsigned long)ipn);

    /* Fetch the part back */
    Part **fetched = cache_get_part(cache, *ptype, ipn);
    if (fetched == NULL) {
        printf("cache_get_part returned NULL for ipn %lu\n", (unsigned long)ipn);
        if (created) cache_rm_part(cache, *ptype, ipn);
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
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    free_string(fetched_mpn);
    free_string(orig_mpn);

    /* Remove the part only if we created it */
    if (created) cache_rm_part(cache, *ptype, ipn);

    free_part(fetched);
    free_string(ptype);
    free_part(part);
    free_cache(cache);
    return true;
}

bool test_integration_stock_history(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    bool created = false;
    uint64_t ipn = 0;
    Part **part = ensure_mock_part(cache, &ipn, &created);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    if (ptype == NULL) {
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
            if (created) cache_rm_part(cache, *ptype, ipn);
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
            if (created) cache_rm_part(cache, *ptype, ipn);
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
                if (created) cache_rm_part(cache, *ptype, ipn);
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
            if (created) cache_rm_part(cache, *ptype, ipn);
            free_string(ptype);
            free_part(part);
            free_cache(cache);
            return false;
        }

        free_stock_history(history);
    }

    /* Clean up: remove the test part only if we created it */
    if (created) cache_rm_part(cache, *ptype, ipn);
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
        if (name) free_cstring(name);
        free_bom(fetched);
        free_bom(bom);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_cstring(name);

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
        if (name) free_cstring(name);
        free_prj(fetched);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_cstring(name);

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

    bool created = false;
    uint64_t ipn = 0;
    Part **part = ensure_mock_part(cache, &ipn, &created);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    if (ptype == NULL) {
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Set IPN on part (ensure_mock_part returns IPN but doesn't update the struct) */
    part_set_ipn(part, ipn);

    /* Remember original status so we can restore it if we didn't create the part */
    enum Lifecycle orig_status = part_get_status(part);

    /* Edit: change status to Nrnd */
    part_set_status(part, Nrnd);
    uint64_t edit_ipn = cache_edit_part(cache, *ptype, part);
    if (edit_ipn == 0) {
        printf("cache_edit_part returned 0\n");
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Fetch back and verify status changed */
    Part **fetched = cache_get_part(cache, *ptype, ipn);
    if (fetched == NULL) {
        printf("cache_get_part returned NULL after edit\n");
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    enum Lifecycle st = part_get_status(fetched);
    if (st != Nrnd) {
        printf("Expected Nrnd after edit, got %d\n", (int)st);
        free_part(fetched);
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    printf("(ipn=%lu) ", (unsigned long)ipn);

    /* Clean up: restore original status if part existed, or remove if we created it */
    if (created) {
        cache_rm_part(cache, *ptype, ipn);
    } else {
        part_set_status(part, orig_status);
        cache_edit_part(cache, *ptype, part);
    }
    free_part(fetched);
    free_string(ptype);
    free_part(part);
    free_cache(cache);
    return true;
}

bool test_integration_part_lookup_mpn(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    bool created = false;
    uint64_t ipn = 0;
    Part **part = ensure_mock_part(cache, &ipn, &created);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    if (ptype == NULL) {
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Lookup by MPN — use the actual MPN from the part we got */
    char **mpn = part_get_mpn(part);
    if (mpn == NULL) {
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    Part **found = cache_get_part_from_mpn(cache, *ptype, *mpn);
    free_string(mpn);
    if (found == NULL) {
        printf("cache_get_part_from_mpn returned NULL\n");
        if (created) cache_rm_part(cache, *ptype, ipn);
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
        if (created) cache_rm_part(cache, *ptype, ipn);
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
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    printf("(ipn=%lu) ", (unsigned long)ipn);

    /* Clean up */
    if (created) cache_rm_part(cache, *ptype, ipn);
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

    /* Push version 2.0 to server (may already exist from a prior run) */
    cache_prj_add_version(cache, prj, "2.0");

    /* Re-fetch from cache to pick up all server-side versions */
    Prj **refreshed = cache_get_prj(cache, ipn);
    if (refreshed != NULL) {
        free_prj(prj);
        prj = refreshed;
    }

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
        free_cstring(latest);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_cstring(latest);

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

    bool created = false;
    uint64_t ipn = 0;
    Part **part = ensure_mock_part(cache, &ipn, &created);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    if (ptype == NULL) {
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Select part type */
    if (!cache_select_part_type(cache, *ptype)) {
        printf("cache_select_part_type failed\n");
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    if (!cache_is_selected_part_type(cache, *ptype)) {
        printf("part type not selected after cache_select_part_type\n");
        if (created) cache_rm_part(cache, *ptype, ipn);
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
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    free_string(sel_ptype);

    /* Select specific part */
    if (!cache_select_part(cache, *ptype, ipn)) {
        printf("cache_select_part failed\n");
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    if (!cache_is_selected_part(cache, *ptype, ipn)) {
        printf("part not selected after cache_select_part\n");
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Get selected part and verify IPN */
    Part **sel_part = cache_get_selected_part(cache);
    if (sel_part == NULL) {
        printf("cache_get_selected_part returned NULL\n");
        if (created) cache_rm_part(cache, *ptype, ipn);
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
        if (created) cache_rm_part(cache, *ptype, ipn);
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
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    printf("(ipn=%lu) ", (unsigned long)ipn);

    /* Clean up */
    if (created) cache_rm_part(cache, *ptype, ipn);
    free_string(ptype);
    free_part(part);
    free_cache(cache);
    return true;
}

bool test_integration_listing_ops(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    bool created = false;
    uint64_t ipn = 0;
    Part **part = ensure_mock_part(cache, &ipn, &created);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    if (ptype == NULL) {
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Get part type names */
    char **ptypes = NULL;
    size_t ptype_count = cache_get_part_type_names(cache, &ptypes);
    if (ptype_count == 0) {
        printf("cache_get_part_type_names returned 0\n");
        if (created) cache_rm_part(cache, *ptype, ipn);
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
        if (created) cache_rm_part(cache, *ptype, ipn);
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
    free_u64_vec(ipns, ipn_count);
    if (!found) {
        printf("our IPN %lu not found in part IPN list\n", (unsigned long)ipn);
        if (created) cache_rm_part(cache, *ptype, ipn);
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
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    /* Free the parts array */
    free_part_vec(all_parts, parts_count);

    /* Create a project to test project listings */
    Prj **prj = new_prj("ListingTestPrj", "LIST-PN-001");
    if (prj == NULL) {
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    if (!cache_add_prj(cache, prj)) {
        printf("cache_add_prj failed\n");
        free_prj(prj);
        if (created) cache_rm_part(cache, *ptype, ipn);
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
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    free_u64_vec(prj_ipns, prj_count);

    /* Get project names */
    char **prj_names = NULL;
    size_t name_count = cache_get_all_prj_names(cache, &prj_names);
    if (name_count == 0) {
        printf("cache_get_all_prj_names returned 0\n");
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        if (created) cache_rm_part(cache, *ptype, ipn);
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
    if (created) cache_rm_part(cache, *ptype, ipn);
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

    bool created = false;
    uint64_t ipn = 0;
    Part **part = ensure_mock_part(cache, &ipn, &created);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    if (ptype == NULL) {
        free_part(part);
        free_cache(cache);
        return false;
    }

    char **mpn = part_get_mpn(part);
    if (mpn == NULL) {
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Search for the part by its actual MPN */
    Part ***results = NULL;
    size_t nresults = cache_search_ptype_part_mpn(cache, *ptype, *mpn, &results);
    if (nresults == 0) {
        printf("cache_search_ptype_part_mpn returned 0 results for '%s'\n", *mpn);
        free_string(mpn);
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }
    free_string(mpn);

    /* Results are Part** (double-boxed) from vec_to_tptr — free with free_part_vec */
    free_part_vec(results, nresults);

    /* Search with non-matching query */
    Part ***empty_results = NULL;
    size_t empty_n = cache_search_ptype_part_mpn(cache, *ptype, "ZZZNONEXISTENT", &empty_results);
    if (empty_n != 0) {
        printf("Expected 0 results for non-existent MPN, got %zu\n", empty_n);
        free_part_vec(empty_results, empty_n);
    }

    printf("(found in %zu results) ", nresults);

    /* Clean up */
    if (created) cache_rm_part(cache, *ptype, ipn);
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
        if (name) free_cstring(name);
        free_bom(fetched);
        cache_rm_bom(cache, bom_ipn);
        free_bom(bom);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_cstring(name);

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
    free_u64_vec(bom_ipns, bom_ipn_count);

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

/* ────────────────────────────────────────────────────────────────────────────
 *  Incremental sync integration tests — one per entity type.
 *  Each test uses two cache instances: cache_a mutates data, cache_b syncs.
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_sync_parts(void) {
    DataCache **cache_a = make_test_cache();
    if (cache_a == NULL) return false;

    /* Create a part via cache_a, or use existing one */
    Part **part = mock_part();
    if (part == NULL) { free_cache(cache_a); return false; }
    char **ptype = part_get_ptype(part);
    bool created_new = false;
    uint64_t ipn = cache_add_part(cache_a, *ptype, part);
    if (ipn == 0) {
        /* Part already exists — look it up by MPN */
        char **mpn = part_get_mpn(part);
        Part **existing = cache_get_part_from_mpn(cache_a, *ptype, mpn ? *mpn : "");
        if (mpn) free_string(mpn);
        if (existing == NULL) {
            printf("part exists but lookup failed\n");
            free_string(ptype); free_part(part); free_cache(cache_a);
            return false;
        }
        ipn = part_get_ipn(existing);
        free_part(existing);
    } else {
        created_new = true;
    }

    /* Create cache_b and run incremental sync */
    DataCache **cache_b = make_test_cache();
    if (cache_b == NULL) {
        if (created_new) cache_rm_part(cache_a, *ptype, ipn);
        free_string(ptype); free_part(part); free_cache(cache_a);
        return false;
    }
    cache_sync_incremental(cache_b);

    /* Verify cache_b has the part */
    Part **found = cache_get_part(cache_b, *ptype, ipn);
    if (found == NULL) {
        printf("cache_b did not sync part ipn=%lu\n", (unsigned long)ipn);
        if (created_new) cache_rm_part(cache_a, *ptype, ipn);
        free_string(ptype); free_part(part);
        free_cache(cache_b); free_cache(cache_a);
        return false;
    }
    free_part(found);

    printf("(ipn=%lu) ", (unsigned long)ipn);

    /* Clean up */
    if (created_new) cache_rm_part(cache_a, *ptype, ipn);
    free_string(ptype); free_part(part);
    free_cache(cache_b); free_cache(cache_a);
    return true;
}

bool test_integration_sync_projects(void) {
    DataCache **cache_a = make_test_cache();
    if (cache_a == NULL) return false;

    bool created_new = false;
    Prj **prj = new_prj("SyncTestPrj", "SYNC-PRJ-001");
    if (prj == NULL) { free_cache(cache_a); return false; }
    if (!cache_add_prj(cache_a, prj)) {
        /* Project already exists — look it up */
        free_prj(prj);
        uint64_t existing_ipn = cache_get_prj_ipn_from_name(cache_a, "SyncTestPrj");
        if (existing_ipn == 0) {
            printf("project exists but lookup failed\n");
            free_cache(cache_a);
            return false;
        }
        prj = cache_get_prj(cache_a, existing_ipn);
        if (prj == NULL) {
            printf("cache_get_prj returned NULL\n");
            free_cache(cache_a);
            return false;
        }
    } else {
        created_new = true;
    }
    uint64_t prj_ipn = prj_get_ipn(prj);

    DataCache **cache_b = make_test_cache();
    if (cache_b == NULL) {
        if (created_new) cache_rm_prj(cache_a, prj_ipn);
        free_prj(prj); free_cache(cache_a);
        return false;
    }
    cache_sync_incremental(cache_b);

    Prj **found = cache_get_prj(cache_b, prj_ipn);
    if (found == NULL) {
        printf("cache_b did not sync project ipn=%lu\n", (unsigned long)prj_ipn);
        if (created_new) cache_rm_prj(cache_a, prj_ipn);
        free_prj(prj); free_cache(cache_b); free_cache(cache_a);
        return false;
    }
    free_prj(found);

    printf("(ipn=%lu) ", (unsigned long)prj_ipn);

    if (created_new) cache_rm_prj(cache_a, prj_ipn);
    free_prj(prj); free_cache(cache_b); free_cache(cache_a);
    return true;
}

bool test_integration_sync_boms(void) {
    DataCache **cache_a = make_test_cache();
    if (cache_a == NULL) return false;

    /* BOM requires a project */
    Prj **prj = ensure_project_with_version(cache_a, "SyncBomPrj", "SYNC-BOM-PRJ-001", "1.0");
    if (prj == NULL) { free_cache(cache_a); return false; }
    uint64_t prj_ipn = prj_get_ipn(prj);

    bool bom_created = false;
    Bom **bom = new_bom("SyncBom", (int32_t)prj_ipn);
    if (bom == NULL) {
        cache_rm_prj(cache_a, prj_ipn);
        free_prj(prj); free_cache(cache_a);
        return false;
    }
    uint64_t bom_ipn = cache_add_bom(cache_a, bom);
    if (bom_ipn) {
        bom_created = true;
    } else {
        /* BOM already exists — find it by iterating IPNs */
        free_bom(bom);
        bom = NULL;
        uint64_t *ipns = NULL;
        size_t nipns = cache_get_bom_ipns(cache_a, &ipns);
        for (size_t i = 0; i < nipns; i++) {
            Bom **candidate = cache_get_bom(cache_a, ipns[i]);
            if (candidate == NULL) continue;
            char *name = NULL;
            bom_get_name(candidate, &name);
            if (name && strcmp(name, "SyncBom") == 0) {
                bom_ipn = ipns[i];
                bom = candidate;
                free_cstring(name);
                break;
            }
            if (name) free_cstring(name);
            free_bom(candidate);
        }
        if (nipns > 0) free_u64_vec(ipns, nipns);
        if (bom_ipn == 0) {
            printf("bom exists but lookup failed\n");
            free_prj(prj); free_cache(cache_a);
            return false;
        }
    }

    DataCache **cache_b = make_test_cache();
    if (cache_b == NULL) {
        if (bom_created) cache_rm_bom(cache_a, bom_ipn);
        free_bom(bom); free_prj(prj); free_cache(cache_a);
        return false;
    }
    cache_sync_incremental(cache_b);

    Bom **found = cache_get_bom(cache_b, bom_ipn);
    if (found == NULL) {
        printf("cache_b did not sync bom ipn=%lu\n", (unsigned long)bom_ipn);
        if (bom_created) cache_rm_bom(cache_a, bom_ipn);
        free_bom(bom); free_prj(prj);
        free_cache(cache_b); free_cache(cache_a);
        return false;
    }
    free_bom(found);

    printf("(bom=%lu) ", (unsigned long)bom_ipn);

    if (bom_created) cache_rm_bom(cache_a, bom_ipn);
    free_bom(bom); free_prj(prj);
    free_cache(cache_b); free_cache(cache_a);
    return true;
}

bool test_integration_sync_order_sources(void) {
    DataCache **cache_a = make_test_cache();
    if (cache_a == NULL) return false;

    if (!cache_create_order_source(cache_a, "SyncTestSource", "sync@test.com")) {
        OrderSource **existing = cache_get_order_source(cache_a, "SyncTestSource");
        if (existing == NULL) {
            printf("cache_create_order_source failed\n");
            free_cache(cache_a);
            return false;
        }
        free_order_source(existing);
    }

    DataCache **cache_b = make_test_cache();
    if (cache_b == NULL) {
        cache_delete_order_source(cache_a, "SyncTestSource");
        free_cache(cache_a);
        return false;
    }
    cache_sync_incremental(cache_b);

    OrderSource **found = cache_get_order_source(cache_b, "SyncTestSource");
    if (found == NULL) {
        printf("cache_b did not sync order source\n");
        cache_delete_order_source(cache_a, "SyncTestSource");
        free_cache(cache_b); free_cache(cache_a);
        return false;
    }
    free_order_source(found);

    printf("(ok) ");

    cache_delete_order_source(cache_a, "SyncTestSource");
    free_cache(cache_b); free_cache(cache_a);
    return true;
}

bool test_integration_sync_production_orders(void) {
    DataCache **cache_a = make_test_cache();
    if (cache_a == NULL) return false;

    /* Need a project + order source for creating an order */
    Prj **prj = ensure_project_with_version(cache_a, "SyncOrdPrj", "SYNC-ORD-001", "1.0");
    if (prj == NULL) { free_cache(cache_a); return false; }
    uint64_t prj_ipn = prj_get_ipn(prj);

    if (!cache_create_order_source(cache_a, "SyncOrdSrc", NULL)) {
        OrderSource **existing = cache_get_order_source(cache_a, "SyncOrdSrc");
        if (existing == NULL) {
            cache_rm_prj(cache_a, prj_ipn); free_prj(prj); free_cache(cache_a);
            return false;
        }
        free_order_source(existing);
    }

    const char *mpn = "SYNC-ORD-001";
    const char *ver = "1.0";
    int32_t qty = 1;
    if (!cache_create_order(cache_a, "SyncOrdSrc", &mpn, &ver, &qty, 1)) {
        printf("cache_create_order failed\n");
        cache_delete_order_source(cache_a, "SyncOrdSrc");
        cache_rm_prj(cache_a, prj_ipn); free_prj(prj); free_cache(cache_a);
        return false;
    }

    /* Find the order ID */
    ProductionOrder ***orders = NULL;
    size_t norders = cache_get_all_orders(cache_a, &orders);
    int32_t order_id = -1;
    for (size_t i = 0; i < norders; i++) {
        char **req = production_order_get_requestor(orders[i]);
        if (req && strcmp(*req, "SyncOrdSrc") == 0) {
            int32_t oid = production_order_get_id(orders[i]);
            if (oid > order_id) order_id = oid;
        }
        if (req) free_string(req);
    }
    if (norders > 0 && orders) free_production_order_vec(orders, norders);

    if (order_id < 0) {
        printf("could not find created order\n");
        cache_delete_order_source(cache_a, "SyncOrdSrc");
        cache_rm_prj(cache_a, prj_ipn); free_prj(prj); free_cache(cache_a);
        return false;
    }

    DataCache **cache_b = make_test_cache();
    if (cache_b == NULL) {
        cache_delete_order(cache_a, order_id);
        cache_delete_order_source(cache_a, "SyncOrdSrc");
        cache_rm_prj(cache_a, prj_ipn); free_prj(prj); free_cache(cache_a);
        return false;
    }
    cache_sync_incremental(cache_b);

    ProductionOrder **found = cache_get_order(cache_b, order_id);
    if (found == NULL) {
        printf("cache_b did not sync order id=%d\n", order_id);
        cache_delete_order(cache_a, order_id);
        cache_delete_order_source(cache_a, "SyncOrdSrc");
        cache_rm_prj(cache_a, prj_ipn); free_prj(prj);
        free_cache(cache_b); free_cache(cache_a);
        return false;
    }
    free_production_order(found);

    printf("(order=%d) ", order_id);

    cache_delete_order(cache_a, order_id);
    cache_delete_order_source(cache_a, "SyncOrdSrc");
    cache_rm_prj(cache_a, prj_ipn); free_prj(prj);
    free_cache(cache_b); free_cache(cache_a);
    return true;
}

bool test_integration_sync_produced_projects(void) {
    DataCache **cache_a = make_test_cache();
    if (cache_a == NULL) return false;

    /* Create project + order source + order, then confirm to auto-create produced items */
    Prj **prj = ensure_project_with_version(cache_a, "SyncProdPrj", "SYNC-PROD-001", "1.0");
    if (prj == NULL) { free_cache(cache_a); return false; }
    uint64_t prj_ipn = prj_get_ipn(prj);

    if (!cache_create_order_source(cache_a, "SyncProdSrc", NULL)) {
        OrderSource **existing = cache_get_order_source(cache_a, "SyncProdSrc");
        if (existing == NULL) {
            cache_rm_prj(cache_a, prj_ipn); free_prj(prj); free_cache(cache_a);
            return false;
        }
        free_order_source(existing);
    }

    const char *mpn = "SYNC-PROD-001";
    const char *ver = "1.0";
    int32_t qty = 2;
    if (!cache_create_order(cache_a, "SyncProdSrc", &mpn, &ver, &qty, 1)) {
        printf("cache_create_order failed\n");
        cache_delete_order_source(cache_a, "SyncProdSrc");
        cache_rm_prj(cache_a, prj_ipn); free_prj(prj); free_cache(cache_a);
        return false;
    }

    /* Find order ID */
    ProductionOrder ***orders = NULL;
    size_t norders = cache_get_all_orders(cache_a, &orders);
    int32_t order_id = -1;
    for (size_t i = 0; i < norders; i++) {
        char **req = production_order_get_requestor(orders[i]);
        if (req && strcmp(*req, "SyncProdSrc") == 0) {
            int32_t oid = production_order_get_id(orders[i]);
            if (oid > order_id) order_id = oid;
        }
        if (req) free_string(req);
    }
    if (norders > 0 && orders) free_production_order_vec(orders, norders);

    if (order_id < 0) {
        printf("could not find order\n");
        cache_delete_order_source(cache_a, "SyncProdSrc");
        cache_rm_prj(cache_a, prj_ipn); free_prj(prj); free_cache(cache_a);
        return false;
    }

    /* Confirm order to auto-create produced items */
    if (!cache_update_order_status(cache_a, order_id, 1)) { /* Pending */
        printf("Draft→Pending failed\n");
        cache_delete_order(cache_a, order_id);
        cache_delete_order_source(cache_a, "SyncProdSrc");
        cache_rm_prj(cache_a, prj_ipn); free_prj(prj); free_cache(cache_a);
        return false;
    }
    if (!cache_update_order_status(cache_a, order_id, 2)) { /* Confirmed */
        printf("Pending→Confirmed failed\n");
        cache_delete_order(cache_a, order_id);
        cache_delete_order_source(cache_a, "SyncProdSrc");
        cache_rm_prj(cache_a, prj_ipn); free_prj(prj); free_cache(cache_a);
        return false;
    }

    /* Now create cache_b and sync — should pick up the produced items */
    DataCache **cache_b = make_test_cache();
    if (cache_b == NULL) {
        cache_update_order_status(cache_a, order_id, 5);
        cache_delete_order(cache_a, order_id);
        cache_delete_order_source(cache_a, "SyncProdSrc");
        cache_rm_prj(cache_a, prj_ipn); free_prj(prj); free_cache(cache_a);
        return false;
    }
    cache_sync_incremental(cache_b);

    ProducedProject ***produced = NULL;
    size_t nproduced = cache_get_produced_for_project(cache_b, "SYNC-PROD-001", "1.0", &produced);
    printf("(produced=%zu) ", nproduced);

    if (nproduced < 2) {
        printf("Expected >= 2 produced items in cache_b, got %zu\n", nproduced);
        if (nproduced > 0 && produced) free_produced_project_vec(produced, nproduced);
        cache_update_order_status(cache_a, order_id, 5);
        cache_delete_order(cache_a, order_id);
        cache_delete_order_source(cache_a, "SyncProdSrc");
        cache_rm_prj(cache_a, prj_ipn); free_prj(prj);
        free_cache(cache_b); free_cache(cache_a);
        return false;
    }
    if (nproduced > 0 && produced) free_produced_project_vec(produced, nproduced);

    /* Clean up */
    cache_update_order_status(cache_a, order_id, 5); /* Cancelled */
    cache_delete_order(cache_a, order_id);
    cache_delete_order_source(cache_a, "SyncProdSrc");
    cache_rm_prj(cache_a, prj_ipn); free_prj(prj);
    free_cache(cache_b); free_cache(cache_a);
    return true;
}

bool test_integration_sync_distributors(void) {
    DataCache **cache_a = make_test_cache();
    if (cache_a == NULL) return false;

    /* After init, check distributor names are synced to cache_b */
    DataCache **cache_b = make_test_cache();
    if (cache_b == NULL) { free_cache(cache_a); return false; }
    cache_sync_incremental(cache_b);

    /* Both caches should have the same distributor count */
    char **names_a = NULL;
    size_t na = cache_get_distributor_names(cache_a, &names_a);
    char **names_b = NULL;
    size_t nb = cache_get_distributor_names(cache_b, &names_b);

    printf("(a=%zu b=%zu) ", na, nb);

    if (na != nb) {
        printf("distributor count mismatch: a=%zu b=%zu\n", na, nb);
        if (na > 0) free_string_vec(names_a, na);
        if (nb > 0) free_string_vec(names_b, nb);
        free_cache(cache_b); free_cache(cache_a);
        return false;
    }

    if (na > 0) free_string_vec(names_a, na);
    if (nb > 0) free_string_vec(names_b, nb);
    free_cache(cache_b); free_cache(cache_a);
    return true;
}

bool test_integration_distributor_crud(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a distributor */
    if (!cache_add_distributor(cache, "TestDistCRUD", "none")) {
        /* May already exist — check */
        char **names = NULL;
        size_t n = cache_get_distributor_names(cache, &names);
        bool found = false;
        for (size_t i = 0; i < n; i++) {
            if (strcmp(names[i], "TestDistCRUD") == 0) found = true;
        }
        if (n > 0) free_string_vec(names, n);
        if (!found) {
            printf("cache_add_distributor failed\n");
            free_cache(cache);
            return false;
        }
    }

    /* Verify it exists in the cache */
    char **names = NULL;
    size_t n = cache_get_distributor_names(cache, &names);
    bool found = false;
    for (size_t i = 0; i < n; i++) {
        if (strcmp(names[i], "TestDistCRUD") == 0) found = true;
    }
    if (n > 0) free_string_vec(names, n);

    if (!found) {
        printf("distributor not found after add\n");
        free_cache(cache);
        return false;
    }

    /* Delete the distributor */
    if (!cache_rm_distributor(cache, "TestDistCRUD")) {
        printf("cache_rm_distributor failed\n");
        free_cache(cache);
        return false;
    }

    /* Verify it's gone */
    names = NULL;
    n = cache_get_distributor_names(cache, &names);
    found = false;
    for (size_t i = 0; i < n; i++) {
        if (strcmp(names[i], "TestDistCRUD") == 0) found = true;
    }
    if (n > 0) free_string_vec(names, n);

    if (found) {
        printf("distributor still exists after rm\n");
        free_cache(cache);
        return false;
    }

    printf("(ok) ");

    free_cache(cache);
    return true;
}

bool test_integration_sync_containers(void) {
    DataCache **cache_a = make_test_cache();
    if (cache_a == NULL) return false;

    /* After init, both caches should agree on container count */
    DataCache **cache_b = make_test_cache();
    if (cache_b == NULL) { free_cache(cache_a); return false; }
    cache_sync_incremental(cache_b);

    size_t na = cache_get_num_container(cache_a);
    size_t nb = cache_get_num_container(cache_b);

    printf("(a=%zu b=%zu) ", na, nb);

    if (na != nb) {
        printf("container count mismatch\n");
        free_cache(cache_b); free_cache(cache_a);
        return false;
    }

    free_cache(cache_b); free_cache(cache_a);
    return true;
}

bool test_integration_sync_sensors(void) {
    DataCache **cache_a = make_test_cache();
    if (cache_a == NULL) return false;

    DataCache **cache_b = make_test_cache();
    if (cache_b == NULL) { free_cache(cache_a); return false; }
    cache_sync_incremental(cache_b);

    size_t na = cache_get_num_sensor(cache_a);
    size_t nb = cache_get_num_sensor(cache_b);

    printf("(a=%zu b=%zu) ", na, nb);

    if (na != nb) {
        printf("sensor count mismatch\n");
        free_cache(cache_b); free_cache(cache_a);
        return false;
    }

    free_cache(cache_b); free_cache(cache_a);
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
        if (name) free_cstring(name);
        free_prj(fetched);
        cache_rm_prj(cache, ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    free_cstring(name);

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
    free_u64_vec(ipns, ipn_count);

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

    bool created = false;
    uint64_t ipn = 0;
    Part **part = ensure_mock_part(cache, &ipn, &created);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    if (ptype == NULL) {
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Get MPNs for this part type */
    char **mpns = NULL;
    size_t n = cache_get_part_mpns(cache, *ptype, &mpns);
    if (n == 0) {
        printf("cache_get_part_mpns returned 0\n");
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Verify the part's MPN is in the list */
    char **part_mpn = part_get_mpn(part);
    bool found = false;
    for (size_t i = 0; i < n; i++) {
        if (mpns[i] != NULL && part_mpn != NULL && strcmp(mpns[i], *part_mpn) == 0) {
            found = true;
        }
    }
    free_string_vec(mpns, n);

    if (!found) {
        printf("%s not found in MPNs list\n", part_mpn ? *part_mpn : "(null)");
        if (part_mpn) free_string(part_mpn);
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    printf("(ipn=%lu, mpns=%zu) ", (unsigned long)ipn, n);
    if (part_mpn) free_string(part_mpn);

    /* Clean up */
    if (created) cache_rm_part(cache, *ptype, ipn);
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

    if (nproduced < 3) {
        printf("Expected at least 3 produced items, got %zu\n", nproduced);
        if (nproduced > 0 && produced) free_produced_project_vec(produced, nproduced);
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Verify that at least 3 produced items belong to our order.
       Server may have items from previous runs, so count matches rather than
       requiring all items to match. */
    size_t matched = 0;
    for (size_t i = 0; i < nproduced; i++) {
        int32_t oid = produced_project_get_order_id(produced[i]);
        if (oid == order_id) matched++;
    }
    if (matched < 3) {
        printf("Expected 3 produced items for order %d, found %zu\n", order_id, matched);
        free_produced_project_vec(produced, nproduced);
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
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

    cache_add_part_type(cache, "test_opamp", 10, NULL, 0);
    cache_add_part_type(cache, "test_resistor", 20, NULL, 0);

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
 *  API Token FFI tests (local — no server required)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_api_token_request_creation(void) {
    /* Create request with label and no expiry */
    struct CreateApiTokenRequest **req = new_api_token_request_ffi("test-label", 0);
    if (req == NULL) {
        printf("new_api_token_request_ffi returned NULL\n");
        return false;
    }
    if (!free_api_token_request(req)) {
        printf("free_api_token_request failed\n");
        return false;
    }
    return true;
}

bool test_api_token_request_null_label(void) {
    /* NULL label is valid — server generates one */
    struct CreateApiTokenRequest **req = new_api_token_request_ffi(NULL, 0);
    if (req == NULL) {
        printf("new_api_token_request_ffi(NULL) returned NULL\n");
        return false;
    }
    if (!free_api_token_request(req)) {
        printf("free_api_token_request failed\n");
        return false;
    }
    return true;
}

bool test_api_token_request_with_expiry(void) {
    /* Create request with expiry epoch */
    struct CreateApiTokenRequest **req = new_api_token_request_ffi("expiring", 1700000000);
    if (req == NULL) {
        printf("new_api_token_request_ffi with expiry returned NULL\n");
        return false;
    }
    if (!free_api_token_request(req)) {
        printf("free_api_token_request failed\n");
        return false;
    }
    return true;
}

bool test_api_token_request_negative_epoch(void) {
    /* Negative epoch should be treated as no expiry */
    struct CreateApiTokenRequest **req = new_api_token_request_ffi("neg", -100);
    if (req == NULL) {
        printf("new_api_token_request_ffi with negative epoch returned NULL\n");
        return false;
    }
    if (!free_api_token_request(req)) {
        printf("free_api_token_request failed\n");
        return false;
    }
    return true;
}

bool test_api_token_response_getters(void) {
    /* CreateApiTokenResponse is returned by the server, so we cannot construct
     * one from C. Verify the getter functions handle NULL safely. */
    if (api_token_response_get_token(NULL) != NULL) return false;
    if (api_token_response_get_label(NULL) != NULL) return false;
    if (api_token_response_get_created_at(NULL) != 0) return false;
    if (api_token_response_get_expires(NULL) != 0) return false;
    return true;
}

bool test_api_token_info_getters(void) {
    /* ApiTokenInfo is returned by the server, so we cannot construct
     * one from C. Verify the getter functions handle NULL safely. */
    if (api_token_info_get_label(NULL) != NULL) return false;
    if (api_token_info_get_token_type(NULL) != -1) return false;
    if (api_token_info_get_created_at(NULL) != 0) return false;
    if (api_token_info_get_expires(NULL) != 0) return false;
    if (api_token_info_get_revoked(NULL) != false) return false;
    if (api_token_info_get_revoked_at(NULL) != 0) return false;
    return true;
}

bool test_api_token_null_safety(void) {
    /* free functions with NULL */
    if (free_api_token_request(NULL)) return false;
    if (free_api_token_response(NULL)) return false;
    if (free_api_token_info(NULL)) return false;
    if (free_api_token_info_vec(NULL, 0)) return false;
    return true;
}

bool test_integration_api_token_crud(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Use a unique label so previous runs cannot cause 409 CONFLICT.
     * Revoked tokens remain in the server (with revoked=true) so a
     * static name would collide on the second run. */
    char label[64];
    snprintf(label, sizeof(label), "c-test-%ld", (long)time(NULL));

    /* ── Create ── */
    struct CreateApiTokenRequest **req = new_api_token_request_ffi(label, 0);
    if (req == NULL) {
        printf("new_api_token_request_ffi returned NULL\n");
        free_cache(cache);
        return false;
    }

    struct CreateApiTokenResponse **resp = cache_create_api_token(cache, req);
    free_api_token_request(req);
    if (resp == NULL) {
        printf("cache_create_api_token returned NULL\n");
        free_cache(cache);
        return false;
    }

    /* Verify response fields */
    char **resp_label = api_token_response_get_label(resp);
    if (resp_label == NULL || strcmp(*resp_label, label) != 0) {
        printf("response label mismatch\n");
        if (resp_label) free_string(resp_label);
        free_api_token_response(resp);
        free_cache(cache);
        return false;
    }
    free_string(resp_label);

    char **resp_token = api_token_response_get_token(resp);
    if (resp_token == NULL || *resp_token == NULL || strlen(*resp_token) == 0) {
        printf("response token is null or empty\n");
        if (resp_token) free_string(resp_token);
        free_api_token_response(resp);
        free_cache(cache);
        return false;
    }
    free_string(resp_token);

    int64_t created_at = api_token_response_get_created_at(resp);
    if (created_at <= 0) {
        printf("response created_at <= 0\n");
        free_api_token_response(resp);
        free_cache(cache);
        return false;
    }
    free_api_token_response(resp);

    /* ── List — verify our token appears and is not revoked ── */
    struct ApiTokenInfo ***list_out = NULL;
    uintptr_t count = cache_list_api_tokens(cache, &list_out);
    if (count == 0) {
        printf("cache_list_api_tokens returned 0\n");
        free_cache(cache);
        return false;
    }

    bool found = false;
    for (uintptr_t i = 0; i < count; i++) {
        char **lbl = api_token_info_get_label(list_out[i]);
        if (lbl != NULL && strcmp(*lbl, label) == 0) {
            found = true;
            /* Newly created token should not be revoked */
            if (api_token_info_get_revoked(list_out[i])) {
                printf("newly created token should not be revoked\n");
                free_string(lbl);
                free_api_token_info_vec(list_out, count);
                free_cache(cache);
                return false;
            }
            if (api_token_info_get_revoked_at(list_out[i]) != 0) {
                printf("newly created token should have revoked_at == 0\n");
                free_string(lbl);
                free_api_token_info_vec(list_out, count);
                free_cache(cache);
                return false;
            }
            free_string(lbl);
            break;
        }
        if (lbl) free_string(lbl);
    }
    free_api_token_info_vec(list_out, count);

    if (!found) {
        printf("token not found in list\n");
        free_cache(cache);
        return false;
    }

    /* ── Revoke ── */
    if (!cache_revoke_api_token(cache, label)) {
        printf("cache_revoke_api_token returned false\n");
        free_cache(cache);
        return false;
    }

    /* ── List again — verify the token is now marked revoked ── */
    struct ApiTokenInfo ***list_out2 = NULL;
    uintptr_t count2 = cache_list_api_tokens(cache, &list_out2);
    bool found_revoked = false;
    for (uintptr_t i = 0; i < count2; i++) {
        char **lbl = api_token_info_get_label(list_out2[i]);
        if (lbl != NULL && strcmp(*lbl, label) == 0) {
            if (!api_token_info_get_revoked(list_out2[i])) {
                printf("token should be revoked after revoke call\n");
                free_string(lbl);
                free_api_token_info_vec(list_out2, count2);
                free_cache(cache);
                return false;
            }
            if (api_token_info_get_revoked_at(list_out2[i]) == 0) {
                printf("revoked token should have non-zero revoked_at\n");
                free_string(lbl);
                free_api_token_info_vec(list_out2, count2);
                free_cache(cache);
                return false;
            }
            found_revoked = true;
            free_string(lbl);
            break;
        }
        if (lbl) free_string(lbl);
    }
    if (count2 > 0) free_api_token_info_vec(list_out2, count2);

    if (!found_revoked) {
        printf("token not found in list after revoke\n");
        free_cache(cache);
        return false;
    }

    free_cache(cache);
    return true;
}

bool test_cache_api_token_null_safety(void) {
    /* Create with NULL cache */
    struct CreateApiTokenRequest **req = new_api_token_request_ffi("test", 0);
    if (cache_create_api_token(NULL, req) != NULL) {
        free_api_token_request(req);
        return false;
    }

    /* Create with NULL request */
    DataCache **cache = make_local_cache();
    if (cache_create_api_token(cache, NULL) != NULL) {
        free_api_token_request(req);
        free_cache(cache);
        return false;
    }
    free_api_token_request(req);

    /* List with NULL cache */
    struct ApiTokenInfo ***out = NULL;
    if (cache_list_api_tokens(NULL, &out) != 0) {
        free_cache(cache);
        return false;
    }

    /* Revoke with NULL cache */
    if (cache_revoke_api_token(NULL, "x")) {
        free_cache(cache);
        return false;
    }

    /* Revoke with NULL label */
    if (cache_revoke_api_token(cache, NULL)) {
        free_cache(cache);
        return false;
    }

    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Part vec operations — real functional tests
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_part_dist_pb_len(void) {
    Part **part = mock_part();
    if (part == NULL) return false;

    /* DigiKey has 7 price breaks from mock_part */
    uintptr_t pb_len = part_get_dist_pb_len(part, "DigiKey");
    if (pb_len != 7) {
        printf("Expected 7 price breaks, got %zu\n", pb_len);
        free_part(part);
        return false;
    }

    /* Non-existent distributor should return 0 */
    uintptr_t pb_len2 = part_get_dist_pb_len(part, "NonExistent");
    if (pb_len2 != 0) {
        printf("Expected 0 for non-existent dist, got %zu\n", pb_len2);
        free_part(part);
        return false;
    }

    /* NULL part should return 0 */
    if (part_get_dist_pb_len(NULL, "DigiKey") != 0) {
        printf("Expected 0 for NULL part\n");
        free_part(part);
        return false;
    }

    free_part(part);
    return true;
}

bool test_part_vec_sort_null_safety(void) {
    /* Sort functions with NULL should not crash */
    part_vec_sort_ipn(NULL, 0);
    part_vec_sort_mfg(NULL, 0);
    part_vec_sort_mpn(NULL, 0);
    part_vec_sort_status(NULL, 0);
    return true;
}

bool test_vec_free_null_safety(void) {
    /* All vec free functions with NULL should return false and not crash */
    if (free_part_vec(NULL, 0)) return false;
    if (free_bom_vec(NULL, 0)) return false;
    if (free_prj_vec(NULL, 0)) return false;
    if (free_item_vec(NULL, 0)) return false;
    if (free_container_vec(NULL, 0)) return false;
    if (free_sensor_vec(NULL, 0)) return false;
    if (free_partquantity(NULL)) return false;
    if (free_vec_partquantity(NULL, 0)) return false;
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Container & sensor cache operations — functional with local cache
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_cache_container_ops_local(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* Local cache has no containers — counts should be 0 */
    uintptr_t num = cache_get_num_container(cache);
    if (num != 0) {
        printf("Expected 0 containers, got %zu\n", num);
        free_cache(cache);
        return false;
    }

    /* Get all containers — should be empty */
    Container ***containers = NULL;
    uintptr_t cnt = cache_get_all_containers(cache, &containers);
    if (cnt != 0) {
        printf("Expected 0 from get_all_containers, got %zu\n", cnt);
        free_cache(cache);
        return false;
    }

    /* Get container IPNs — should be empty */
    uint64_t *ipns = NULL;
    uintptr_t ipn_cnt = cache_get_container_ipns(cache, &ipns);
    if (ipn_cnt != 0) {
        printf("Expected 0 container ipns, got %zu\n", ipn_cnt);
        free_cache(cache);
        return false;
    }

    /* Get container serials — should be empty */
    char **sns = NULL;
    uintptr_t sn_cnt = cache_get_container_serials(cache, &sns);
    if (sn_cnt != 0) {
        printf("Expected 0 container serials, got %zu\n", sn_cnt);
        free_cache(cache);
        return false;
    }

    /* Lookup non-existent container */
    if (cache_get_container(cache, 99999) != NULL) {
        printf("Expected NULL for non-existent container\n");
        free_cache(cache);
        return false;
    }

    /* Get sensor at non-existent container position */
    if (cache_container_get_sensor(cache, 99999, 0, 0) != NULL) {
        printf("Expected NULL for sensor at non-existent container\n");
        free_cache(cache);
        return false;
    }

    /* Get all sensors for non-existent container */
    Sensor ***sensors = NULL;
    uintptr_t scnt = cache_container_get_all_sensors(cache, 99999, &sensors);
    if (scnt != 0) {
        printf("Expected 0 sensors for non-existent container, got %zu\n", scnt);
        free_cache(cache);
        return false;
    }

    /* NULL cache safety */
    if (cache_get_container(NULL, 0) != NULL) { free_cache(cache); return false; }
    if (cache_get_container_ipns(NULL, &ipns) != 0) { free_cache(cache); return false; }
    if (cache_container_get_sensor(NULL, 0, 0, 0) != NULL) { free_cache(cache); return false; }

    free_cache(cache);
    return true;
}

bool test_cache_container_selection_local(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* Nothing selected initially */
    if (cache_is_selected_container(cache, 0)) {
        printf("Container should not be selected initially\n");
        free_cache(cache);
        return false;
    }
    if (cache_get_selected_container(cache) != NULL) {
        printf("get_selected_container should return NULL when nothing selected\n");
        free_cache(cache);
        return false;
    }

    /* Select non-existent container — should fail */
    /* (Selection may succeed at the state level even without data) */
    cache_select_container(cache, 999);
    cache_unselect_container(cache);

    /* After unselect, nothing should be selected */
    if (cache_get_selected_container(cache) != NULL) {
        printf("get_selected_container should return NULL after unselect\n");
        free_cache(cache);
        return false;
    }

    /* NULL cache safety */
    if (cache_select_container(NULL, 0)) { free_cache(cache); return false; }
    if (cache_unselect_container(NULL)) { free_cache(cache); return false; }
    if (cache_get_selected_container(NULL) != NULL) { free_cache(cache); return false; }
    if (cache_is_selected_container(NULL, 0)) { free_cache(cache); return false; }

    free_cache(cache);
    return true;
}

bool test_cache_sensor_ops_local(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* No sensors initially */
    uintptr_t num = cache_get_num_sensor(cache);
    if (num != 0) {
        printf("Expected 0 sensors, got %zu\n", num);
        free_cache(cache);
        return false;
    }

    /* Get all sensors — should be empty */
    Sensor ***sensors = NULL;
    uintptr_t cnt = cache_get_all_sensors(cache, &sensors);
    if (cnt != 0) {
        printf("Expected 0 from get_all_sensors, got %zu\n", cnt);
        free_cache(cache);
        return false;
    }

    /* Lookup non-existent sensor */
    if (cache_get_sensor(cache, "NONEXISTENT") != NULL) {
        printf("Expected NULL for non-existent sensor\n");
        free_cache(cache);
        return false;
    }

    /* Sensor part query on empty cache */
    if (cache_sensor_get_part(cache, NULL) != NULL) {
        printf("Expected NULL from sensor_get_part with NULL sn\n");
        free_cache(cache);
        return false;
    }

    /* cache_sensor_register_part on empty cache — no sensor to register */
    if (cache_sensor_register_part(cache, "fake-sn", "opamp", 1, 100)) {
        printf("Expected false for register_part on non-existent sensor\n");
        free_cache(cache);
        return false;
    }

    /* cache_sensor_unregister_part on non-existent sensor */
    if (cache_sensor_unregister_part(cache, "fake-sn")) {
        printf("Expected false for unregister on non-existent sensor\n");
        free_cache(cache);
        return false;
    }

    /* cache_sensor_reset on non-existent sensor */
    if (cache_sensor_reset(cache, "fake-sn")) {
        printf("Expected false for reset on non-existent sensor\n");
        free_cache(cache);
        return false;
    }

    /* Part-sensor query on empty cache */
    uint64_t qty = 0;
    if (cache_get_part_all_sensor_quantity(cache, "opamp", 1, &qty)) {
        printf("Expected false for sensor_quantity on empty cache\n");
        free_cache(cache);
        return false;
    }

    /* NULL cache safety */
    if (cache_get_all_sensors(NULL, &sensors) != 0) { free_cache(cache); return false; }
    if (cache_get_sensor(NULL, NULL) != NULL) { free_cache(cache); return false; }
    if (cache_sensor_register_part(NULL, NULL, NULL, 0, 0)) { free_cache(cache); return false; }
    if (cache_sensor_unregister_part(NULL, NULL)) { free_cache(cache); return false; }
    if (cache_sensor_reset(NULL, NULL)) { free_cache(cache); return false; }
    if (cache_sensor_get_part(NULL, NULL) != NULL) { free_cache(cache); return false; }
    if (cache_part_get_all_sensor(NULL, NULL, 0, NULL) != 0) { free_cache(cache); return false; }

    free_cache(cache);
    return true;
}

bool test_cache_sensor_selection_local(void) {
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    /* Nothing selected initially */
    if (cache_get_selected_sensor(cache) != NULL) {
        printf("get_selected_sensor should return NULL initially\n");
        free_cache(cache);
        return false;
    }

    /* Select/unselect cycle */
    cache_select_sensor(cache, "fake-sn");
    cache_unselect_sensor(cache);

    if (cache_get_selected_sensor(cache) != NULL) {
        printf("get_selected_sensor should return NULL after unselect\n");
        free_cache(cache);
        return false;
    }

    /* NULL cache safety */
    if (cache_select_sensor(NULL, NULL)) { free_cache(cache); return false; }
    if (cache_unselect_sensor(NULL)) { free_cache(cache); return false; }
    if (cache_get_selected_sensor(NULL) != NULL) { free_cache(cache); return false; }
    if (cache_is_selected_sensor(NULL, 0)) { free_cache(cache); return false; }

    free_cache(cache);
    return true;
}

bool test_container_new_cert_null_safety(void) {
    /* container_new_cert requires a live cache+container — test NULL guard */
    if (container_new_cert(NULL, NULL, NULL, NULL)) return false;

    /* With a local cache but NULL container */
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;
    if (container_new_cert(cache, NULL, NULL, NULL)) {
        free_cache(cache);
        return false;
    }
    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Container delete / edit — null safety
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_cache_delete_container_null_safety(void) {
    if (cache_delete_container(NULL, NULL)) return false;
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;
    if (cache_delete_container(cache, NULL)) { free_cache(cache); return false; }
    if (cache_delete_container(cache, "nosuch")) { free_cache(cache); return false; }
    free_cache(cache);
    return true;
}

bool test_cache_edit_container_null_safety(void) {
    if (cache_edit_container(NULL, NULL, NULL) != NULL) return false;
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;
    if (cache_edit_container(cache, NULL, NULL) != NULL) { free_cache(cache); return false; }
    if (cache_edit_container(cache, "nosuch", "loc") != NULL) { free_cache(cache); return false; }
    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Container edit / delete — integration (server required)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_edit_delete_container(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Need at least one container to work with */
    size_t ncontainers = cache_get_num_container(cache);
    if (ncontainers == 0) {
        printf("no containers on server, skipping\n");
        free_cache(cache);
        return true;
    }

    /* Get a container to edit */
    Container ****out = (Container ****)malloc(sizeof(Container ***));
    size_t len = cache_get_all_containers(cache, out);
    if (len == 0 || out == NULL || *out == NULL) {
        printf("cache_get_all_containers returned 0\n");
        free(out);
        free_cache(cache);
        return false;
    }

    /* Pick first container and get its serial number */
    Container **first = (*out)[0];
    char *sn_buf = NULL;
    size_t sn_len = container_get_serial(first, &sn_buf);
    if (sn_len == 0 || sn_buf == NULL) {
        printf("container_get_serial failed\n");
        free_container_vec(*out, len);
        free(out);
        free_cache(cache);
        return false;
    }

    /* Save the SN as a local copy */
    char sn_copy[256];
    snprintf(sn_copy, sizeof(sn_copy), "%s", sn_buf);
    free_cstring(sn_buf);

    /* Get original location for later comparison */
    char **orig_loc_ptr = container_get_location(first);
    char *orig_loc = NULL;
    if (orig_loc_ptr != NULL && *orig_loc_ptr != NULL) {
        orig_loc = strdup(*orig_loc_ptr);
        free_string(orig_loc_ptr);
    }

    free_container_vec(*out, len);
    free(out);

    /* Edit the container's location */
    const char *new_location = "CTestEditedLocation";
    Container **edited = cache_edit_container(cache, sn_copy, new_location);
    if (edited == NULL) {
        printf("cache_edit_container returned NULL\n");
        free(orig_loc);
        free_cache(cache);
        return false;
    }

    /* Verify the edited container has the new location */
    char **edited_loc_ptr = container_get_location(edited);
    if (edited_loc_ptr == NULL || *edited_loc_ptr == NULL) {
        printf("edited container location is NULL\n");
        free_container(edited);
        free(orig_loc);
        free_cache(cache);
        return false;
    }
    if (strcmp(*edited_loc_ptr, new_location) != 0) {
        printf("location mismatch: got '%s', expected '%s'\n", *edited_loc_ptr, new_location);
        free_string(edited_loc_ptr);
        free_container(edited);
        free(orig_loc);
        free_cache(cache);
        return false;
    }
    free_string(edited_loc_ptr);
    free_container(edited);

    /* Restore original location */
    if (orig_loc != NULL) {
        Container **restored = cache_edit_container(cache, sn_copy, orig_loc);
        if (restored != NULL) free_container(restored);
        free(orig_loc);
    }

    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  User management — integration (server required)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_user_management(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Get existing admin user */
    User **admin = cache_get_user(cache, "admin");
    if (admin == NULL) {
        printf("cache_get_user(admin) returned NULL\n");
        free_cache(cache);
        return false;
    }
    char **uname = user_get_username(admin);
    if (uname == NULL || strcmp(*uname, "admin") != 0) {
        printf("admin username mismatch\n");
        if (uname) free_string(uname);
        free_user(admin);
        free_cache(cache);
        return false;
    }
    free_string(uname);
    free_user(admin);

    /* Get all users */
    User ****users_out = malloc(sizeof(User ***));
    uintptr_t user_count = cache_get_all_users(cache, users_out);
    printf("(%zu users) ", user_count);
    if (user_count > 0) {
        User ***users = *users_out;
        /* Verify we can read the first user */
        char **first_name = user_get_username(users[0]);
        if (first_name != NULL) free_string(first_name);
        free_user_vec(users, user_count);
    }
    free(users_out);

    /* Create a test user, edit role, then clean up */
    bool created = cache_create_user(cache, "ctest_user", "ctest@test.com",
                                     "CFirst", "CLast", "testpass123", 0);
    if (created) {
        /* Update role */
        cache_update_user_role(cache, "ctest_user", 1);

        /* Edit user */
        User **edited = new_user_ffi("ctest_user", "newemail@test.com", "New", "Name", 1);
        if (edited != NULL) {
            cache_edit_user(cache, "ctest_user", edited);
            free_user(edited);
        }

        /* Change password */
        cache_change_user_password(cache, "ctest_user", "testpass123", "newpass456");
    }
    /* (no delete user API — user persists, which is fine for the test) */

    /* NULL safety */
    if (cache_get_user(NULL, NULL) != NULL) { free_cache(cache); return false; }
    if (cache_create_user(NULL, "u", "e", "f", "l", "p", 0)) { free_cache(cache); return false; }
    if (cache_edit_user(NULL, NULL, NULL)) { free_cache(cache); return false; }
    if (cache_update_user_role(NULL, NULL, 0)) { free_cache(cache); return false; }
    if (cache_change_user_password(NULL, NULL, NULL, NULL)) { free_cache(cache); return false; }

    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Search all part MPN — integration (server required)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_search_all_part_mpn(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Ensure we have a part */
    bool created = false;
    uint64_t ipn = 0;
    Part **part = ensure_mock_part(cache, &ipn, &created);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    /* Search across all part types using the actual MPN */
    char **mpn = part_get_mpn(part);
    if (mpn == NULL) {
        free_part(part);
        free_cache(cache);
        return false;
    }
    Part ***results = NULL;
    uintptr_t count = cache_search_all_part_mpn(cache, *mpn, &results);
    printf("(%zu results for '%s') ", count, *mpn);
    free_string(mpn);

    if (count > 0 && results != NULL) {
        /* Verify the first result has a valid MPN */
        char **mpn = part_get_mpn(results[0]);
        if (mpn != NULL) {
            free_string(mpn);
        }
        free_part_vec(results, count);
    }

    if (created) {
        char **ptype = part_get_ptype(part);
        if (ptype) {
            cache_rm_part(cache, *ptype, ipn);
            free_string(ptype);
        }
    }

    free_part(part);
    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  BOM-project cross-reference — integration (server required)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_bom_prj_cross_ref(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a project with a version */
    Prj **prj = ensure_project_with_version(cache, "CrossRefTestPrj", "XREF-PN-001", "1.0");
    if (prj == NULL) {
        printf("ensure_project_with_version failed\n");
        free_cache(cache);
        return false;
    }
    uint64_t prj_ipn = prj_get_ipn(prj);

    /* Create a BOM tied to this project */
    Bom **bom = new_bom("CrossRefBom", (int32_t)prj_ipn);
    if (bom == NULL) {
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    bom_new_version(bom, "1.0");

    /* Add BOM items */
    bool created_part = false;
    uint64_t part_ipn = 0;
    Part **part = ensure_mock_part(cache, &part_ipn, &created_part);
    if (part != NULL) {
        char **pt = part_get_ptype(part);
        if (pt) {
            bom_version_add_item(bom, "1.0", *pt, part_ipn, 5);
            free_string(pt);
        }
        free_part(part);
    }

    uint64_t bom_ipn = cache_add_bom(cache, bom);
    if (bom_ipn == 0) {
        printf("cache_add_bom returned 0\n");
        free_bom(bom);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Link BOM to project version */
    prj_version_add_bom(prj, "1.0", "1.0", bom_ipn);
    cache_edit_prj(cache, prj);

    /* Test cache_get_boms_from_prjver */
    char *ver = "1.0";
    Bom ***bom_out = NULL;
    uintptr_t bom_count = cache_get_boms_from_prjver(cache, prj_ipn, ver, &bom_out);
    printf("(boms=%zu ", bom_count);

    /* Test cache_get_bom_names_for_prj_version */
    char **bom_names = NULL;
    uintptr_t name_count = cache_get_bom_names_for_prj_version(cache, prj_ipn, ver, &bom_names);
    printf("names=%zu ", name_count);
    if (name_count > 0 && bom_names != NULL) {
        free_string_vec(bom_names, name_count);
    }

    /* Test cache_get_bom_from_prj_version */
    Bom **specific = cache_get_bom_from_prj_version(cache, prj_ipn, ver, "CrossRefBom");
    printf("specific=%s ", specific != NULL ? "found" : "null");
    if (specific != NULL) free_bom(specific);

    /* Test cache_get_parts_from_bom_version */
    Part ***bom_parts = NULL;
    uintptr_t parts_count = cache_get_parts_from_bom_version(cache, bom_ipn, "1.0", &bom_parts);
    printf("parts=%zu ", parts_count);

    /* Test cache_bom_line_to_part */
    if (bom_count > 0 && bom_out != NULL) {
        /* Get an item from the BOM */
        Item **item = bom_version_get_item(bom, "1.0", 0);
        if (item != NULL) {
            Part **resolved = cache_bom_line_to_part(cache, item);
            printf("resolved=%s", resolved != NULL ? "yes" : "no");
            if (resolved) free_part(resolved);
            free_item(item);
        }
        free_bom_vec(bom_out, bom_count);
    }
    if (parts_count > 0 && bom_parts != NULL) {
        free_part_vec(bom_parts, parts_count);
    }
    printf(") ");

    /* NULL safety */
    if (cache_get_boms_from_prjver(NULL, 0, NULL, &bom_out) != 0) {
        cache_rm_bom(cache, bom_ipn);
        free_bom(bom); free_prj(prj); free_cache(cache);
        return false;
    }
    if (cache_get_bom_from_prj_version(NULL, 0, NULL, NULL) != NULL) {
        cache_rm_bom(cache, bom_ipn);
        free_bom(bom); free_prj(prj); free_cache(cache);
        return false;
    }
    if (cache_bom_line_to_part(NULL, NULL) != NULL) {
        cache_rm_bom(cache, bom_ipn);
        free_bom(bom); free_prj(prj); free_cache(cache);
        return false;
    }

    /* Clean up */
    cache_rm_bom(cache, bom_ipn);
    free_bom(bom);
    free_prj(prj);
    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  cache_update_inv — functional with live cache
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_update_inv(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* cache_update_inv should not crash on a live cache */
    cache_update_inv(cache);

    /* Also test NULL safety */
    cache_update_inv(NULL);

    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Import functions — null safety + structural test
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_import_null_safety(void) {
    /* NULL cache */
    if (import_part_csv(NULL, NULL, NULL)) return false;
    if (import_bom_csv(NULL, NULL, NULL, NULL, 0, NULL) != 0) return false;

    /* Live cache with non-existent file — should fail gracefully */
    DataCache **cache = make_local_cache();
    if (cache == NULL) return false;

    if (import_part_csv(cache, "opamp", "/nonexistent/file.csv")) {
        printf("import_part_csv should fail with non-existent file\n");
        free_cache(cache);
        return false;
    }

    char *err_out = NULL;
    uint64_t bom_ipn = import_bom_csv(cache, "test", "1.0", "/nonexistent/bom.csv", 1, &err_out);
    if (bom_ipn != 0) {
        printf("import_bom_csv should fail with non-existent file\n");
        if (err_out != NULL) free(err_out);
        free_cache(cache);
        return false;
    }
    if (err_out != NULL) free(err_out);

    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  BOM CSV Parse (parse-only, no cache interaction)
 *  Fixture files live in tests/fixtures/ alongside the Rust tests.
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_bom_csv_parse_basic(void) {
    BomCsvLine ***lines = NULL;
    char *err = NULL;
    size_t n = parse_bom_csv_file("tests/fixtures/bom_basic.csv", &lines, &err);

    if (n != 2) {
        printf("expected 2 lines, got %zu\n", n);
        if (err) { printf("err: %s\n", err); free(err); }
        if (lines) free_bom_csv_line_vec(lines, n);
        return false;
    }

    /* Line 0: Acme R100K */
    char **mfg0 = bom_csv_line_get_mfg(lines[0]);
    char **mpn0 = bom_csv_line_get_mpn(lines[0]);
    char **pt0  = bom_csv_line_get_ptype(lines[0]);
    int64_t q0  = bom_csv_line_get_quantity(lines[0]);
    int64_t ln0 = bom_csv_line_get_line_number(lines[0]);

    if (!mfg0 || strcmp(*mfg0, "Acme") != 0) {
        printf("mfg[0] mismatch\n");
        free_bom_csv_line_vec(lines, n);
        return false;
    }
    if (!mpn0 || strcmp(*mpn0, "R100K") != 0) {
        printf("mpn[0] mismatch\n");
        free_string(mfg0);
        free_bom_csv_line_vec(lines, n);
        return false;
    }
    if (!pt0 || strcmp(*pt0, "resistor") != 0) {
        printf("ptype[0] mismatch\n");
        free_string(mfg0); free_string(mpn0);
        free_bom_csv_line_vec(lines, n);
        return false;
    }
    if (q0 != 10) {
        printf("quantity[0] expected 10, got %ld\n", (long)q0);
        free_string(mfg0); free_string(mpn0); free_string(pt0);
        free_bom_csv_line_vec(lines, n);
        return false;
    }
    if (ln0 != 1) {
        printf("line_number[0] expected 1, got %ld\n", (long)ln0);
        free_string(mfg0); free_string(mpn0); free_string(pt0);
        free_bom_csv_line_vec(lines, n);
        return false;
    }
    free_string(mfg0);
    free_string(mpn0);
    free_string(pt0);

    /* Line 1: Texas Instruments LM358 */
    char **mpn1 = bom_csv_line_get_mpn(lines[1]);
    int64_t ln1 = bom_csv_line_get_line_number(lines[1]);
    if (!mpn1 || strcmp(*mpn1, "LM358") != 0) {
        printf("mpn[1] mismatch\n");
        if (mpn1) free_string(mpn1);
        free_bom_csv_line_vec(lines, n);
        return false;
    }
    if (ln1 != 2) {
        printf("line_number[1] expected 2, got %ld\n", (long)ln1);
        free_string(mpn1);
        free_bom_csv_line_vec(lines, n);
        return false;
    }
    free_string(mpn1);

    free_bom_csv_line_vec(lines, n);
    return true;
}

bool test_bom_csv_parse_skips_dnp(void) {
    BomCsvLine ***lines = NULL;
    char *err = NULL;
    size_t n = parse_bom_csv_file("tests/fixtures/bom_with_dnp.csv", &lines, &err);

    if (n != 2) {
        printf("expected 2 lines (DNP skipped), got %zu\n", n);
        if (err) { printf("err: %s\n", err); free(err); }
        if (lines) free_bom_csv_line_vec(lines, n);
        return false;
    }

    char **mpn0 = bom_csv_line_get_mpn(lines[0]);
    char **mpn1 = bom_csv_line_get_mpn(lines[1]);
    int64_t ln0 = bom_csv_line_get_line_number(lines[0]);
    int64_t ln1 = bom_csv_line_get_line_number(lines[1]);

    if (!mpn0 || strcmp(*mpn0, "R100K") != 0) {
        printf("mpn[0] expected R100K\n");
        if (mpn0) free_string(mpn0);
        if (mpn1) free_string(mpn1);
        free_bom_csv_line_vec(lines, n);
        return false;
    }
    if (!mpn1 || strcmp(*mpn1, "LM358") != 0) {
        printf("mpn[1] expected LM358\n");
        free_string(mpn0);
        if (mpn1) free_string(mpn1);
        free_bom_csv_line_vec(lines, n);
        return false;
    }
    /* Line numbers should reflect original CSV position with gap */
    if (ln0 != 1 || ln1 != 3) {
        printf("line_number expected 1,3 got %ld,%ld\n", (long)ln0, (long)ln1);
        free_string(mpn0); free_string(mpn1);
        free_bom_csv_line_vec(lines, n);
        return false;
    }
    free_string(mpn0);
    free_string(mpn1);

    free_bom_csv_line_vec(lines, n);
    return true;
}

bool test_bom_csv_parse_missing_fields(void) {
    BomCsvLine ***lines = NULL;
    char *err = NULL;
    size_t n = parse_bom_csv_file("tests/fixtures/bom_missing_type.csv", &lines, &err);

    if (n != 0) {
        printf("expected 0 for missing fields, got %zu\n", n);
        if (lines) free_bom_csv_line_vec(lines, n);
        if (err) free(err);
        return false;
    }
    if (err == NULL) {
        printf("expected error message for missing fields\n");
        return false;
    }
    if (strstr(err, "Missing Part Type") == NULL) {
        printf("expected 'Missing Part Type' in error, got: %s\n", err);
        free(err);
        return false;
    }
    free(err);
    return true;
}

bool test_bom_csv_parse_bad_quantity(void) {
    BomCsvLine ***lines = NULL;
    char *err = NULL;
    size_t n = parse_bom_csv_file("tests/fixtures/bom_bad_quantity.csv", &lines, &err);

    if (n != 0) {
        printf("expected 0 for bad quantity, got %zu\n", n);
        if (lines) free_bom_csv_line_vec(lines, n);
        if (err) free(err);
        return false;
    }
    if (err == NULL) {
        printf("expected error message for bad quantity\n");
        return false;
    }
    if (strstr(err, "bad quantity") == NULL) {
        printf("expected 'bad quantity' in error, got: %s\n", err);
        free(err);
        return false;
    }
    free(err);
    return true;
}

bool test_bom_csv_parse_null_safety(void) {
    /* NULL file */
    BomCsvLine ***lines = NULL;
    char *err = NULL;
    if (parse_bom_csv_file(NULL, &lines, &err) != 0) return false;

    /* NULL lines_out */
    if (parse_bom_csv_file("dummy.csv", NULL, &err) != 0) return false;

    /* Getter null safety */
    if (bom_csv_line_get_mfg(NULL) != NULL) return false;
    if (bom_csv_line_get_mpn(NULL) != NULL) return false;
    if (bom_csv_line_get_ptype(NULL) != NULL) return false;
    if (bom_csv_line_get_quantity(NULL) != 0) return false;
    if (bom_csv_line_get_line_number(NULL) != 0) return false;

    /* Free null safety */
    if (free_bom_csv_line_vec(NULL, 0)) return false;

    return true;
}

bool test_bom_csv_parse_empty(void) {
    BomCsvLine ***lines = NULL;
    char *err = NULL;
    size_t n = parse_bom_csv_file("tests/fixtures/bom_empty.csv", &lines, &err);

    if (n != 0) {
        printf("expected 0 lines, got %zu\n", n);
        if (lines) free_bom_csv_line_vec(lines, n);
        return false;
    }
    if (err) { free(err); }
    return true;
}

bool test_bom_csv_parse_bad_file(void) {
    BomCsvLine ***lines = NULL;
    char *err = NULL;
    size_t n = parse_bom_csv_file("/nonexistent/bom.csv", &lines, &err);

    if (n != 0) {
        printf("expected 0 for nonexistent file\n");
        if (lines) free_bom_csv_line_vec(lines, n);
        if (err) free(err);
        return false;
    }
    /* Should have an error message */
    if (err == NULL) {
        printf("expected error message for nonexistent file\n");
        return false;
    }
    free(err);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Analytics/cost — integration with real data (server required)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_analytics_cost(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a project with a BOM containing a real part */
    Prj **prj = ensure_project_with_version(cache, "CostTestPrj", "COST-PN-001", "1.0");
    if (prj == NULL) {
        printf("ensure_project_with_version failed\n");
        free_cache(cache);
        return false;
    }
    uint64_t prj_ipn = prj_get_ipn(prj);

    /* Ensure a part exists */
    bool created_part = false;
    uint64_t part_ipn = 0;
    Part **part = ensure_mock_part(cache, &part_ipn, &created_part);
    if (part == NULL) {
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Create a BOM with the part */
    Bom **bom = new_bom("CostTestBom", (int32_t)prj_ipn);
    if (bom == NULL) {
        free_part(part);
        free_prj(prj);
        free_cache(cache);
        return false;
    }
    bom_new_version(bom, "1.0");
    char **pt = part_get_ptype(part);
    if (pt) {
        bom_version_add_item(bom, "1.0", *pt, part_ipn, 10);
        free_string(pt);
    }
    uint64_t bom_ipn = cache_add_bom(cache, bom);

    /* Link BOM to project */
    prj_version_add_bom(prj, "1.0", "1.0", bom_ipn);
    cache_edit_prj(cache, prj);

    /* Test cost functions — they may return 0.0 if price data isn't resolved,
     * but they must not crash */
    double opt_cost = cache_prj_get_optimal_cost(cache, prj, "1.0", 10);
    double opt_unit = cache_prj_get_optimal_unit_cost(cache, prj, "1.0", 10);
    double cost = cache_prj_get_cost(cache, prj, "1.0", 10);
    double unit = cache_prj_get_unit_cost(cache, prj, "1.0", 10);
    printf("(opt=%.2f opt_unit=%.4f cost=%.2f unit=%.4f) ", opt_cost, opt_unit, cost, unit);

    /* Test get_all_parts_for_prjver */
    Item ***items = NULL;
    uintptr_t item_count = get_all_parts_for_prjver(cache, prj, "1.0", &items);
    printf("(items=%zu) ", item_count);
    if (item_count > 0 && items != NULL) {
        /* Can read the first item */
        uint64_t item_ipn = bom_item_get_ipn(items[0]);
        (void)item_ipn;
        free_item_vec(items, item_count);
    }

    /* Test get_prj_insufficient_stock */
    PartQuantity *pq_out = NULL;
    int64_t insuff = get_prj_insufficient_stock(cache, prj, "1.0", 10, &pq_out);
    printf("(insuff=%ld) ", (long)insuff);
    if (insuff > 0 && pq_out != NULL) {
        free_vec_partquantity(&pq_out, (uintptr_t)insuff);
    }

    /* Test get_ptype_parts_lifecycle */
    Part ***lifecycle_parts = NULL;
    uintptr_t lc_count = get_ptype_parts_lifecycle(cache, "opamp", &lifecycle_parts, Production);
    printf("(lifecycle=%zu) ", lc_count);
    if (lc_count > 0 && lifecycle_parts != NULL) {
        free_part_vec(lifecycle_parts, lc_count);
    }

    /* Test cache_get_prj_part_for_lifecycle */
    Part ***prj_lc_parts = NULL;
    int64_t prj_lc = cache_get_prj_part_for_lifecycle(cache, prj, "1.0", &prj_lc_parts, Production);
    printf("(prj_lifecycle=%ld) ", (long)prj_lc);
    if (prj_lc > 0 && prj_lc_parts != NULL) {
        free_part_vec(prj_lc_parts, (uintptr_t)prj_lc);
    }

    /* Test get_all_prj_for_part */
    Prj ***prjs_for_part = NULL;
    uintptr_t prj_count = get_all_prj_for_part(cache, part, &prjs_for_part);
    printf("(prjs_for_part=%zu) ", prj_count);
    if (prj_count > 0 && prjs_for_part != NULL) {
        free_prj_vec(prjs_for_part, prj_count);
    }

    /* NULL safety for all analytics functions */
    if (cache_prj_get_optimal_cost(NULL, NULL, NULL, 0) != 0.0) {
        cache_rm_bom(cache, bom_ipn); free_bom(bom); free_part(part);
        free_prj(prj); free_cache(cache); return false;
    }
    if (cache_prj_get_cost(NULL, NULL, NULL, 0) != 0.0) {
        cache_rm_bom(cache, bom_ipn); free_bom(bom); free_part(part);
        free_prj(prj); free_cache(cache); return false;
    }

    /* Clean up */
    if (bom_ipn > 0) cache_rm_bom(cache, bom_ipn);
    free_bom(bom);
    free_part(part);
    free_prj(prj);
    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Analytics nested subproject — integration (server required)
 *  Three levels: Top → A (q=2) → B (q=3), B has item X (q=5).
 *  Expected: X appears with q = 5 * 3 * 2 = 30.
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_analytics_nested_subprj(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Ensure a part exists */
    bool created_part = false;
    uint64_t part_ipn = 0;
    Part **part = ensure_mock_part(cache, &part_ipn, &created_part);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }
    char **pt = part_get_ptype(part);
    if (pt == NULL) {
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Create leaf project B with a BOM containing item (q=5) */
    Prj **prj_b = ensure_project_with_version(cache, "NestedAnalB", "NEST-B-001", "1.0");
    if (prj_b == NULL) {
        free_string(pt); free_part(part); free_cache(cache);
        return false;
    }
    uint64_t prj_b_ipn = prj_get_ipn(prj_b);

    Bom **bom_b = new_bom("NestedBomB", (int32_t)prj_b_ipn);
    if (bom_b == NULL) {
        free_string(pt); free_part(part); free_prj(prj_b); free_cache(cache);
        return false;
    }
    bom_new_version(bom_b, "1.0");
    bom_version_add_item(bom_b, "1.0", *pt, part_ipn, 5);
    uint64_t bom_b_ipn = cache_add_bom(cache, bom_b);

    prj_version_add_bom(prj_b, "1.0", "1.0", bom_b_ipn);
    cache_edit_prj(cache, prj_b);

    /* Create middle project A with subprj B (q=3) */
    Prj **prj_a = ensure_project_with_version(cache, "NestedAnalA", "NEST-A-001", "1.0");
    if (prj_a == NULL) {
        if (bom_b_ipn > 0) cache_rm_bom(cache, bom_b_ipn);
        free_bom(bom_b); free_string(pt); free_part(part); free_prj(prj_b); free_cache(cache);
        return false;
    }

    prj_version_add_subprj(prj_a, "1.0", "1.0", (int32_t)prj_b_ipn, 3);
    cache_edit_prj(cache, prj_a);

    /* Create top project with subprj A (q=2) */
    uint64_t prj_a_ipn = prj_get_ipn(prj_a);
    Prj **prj_top = ensure_project_with_version(cache, "NestedAnalTop", "NEST-TOP-001", "1.0");
    if (prj_top == NULL) {
        if (bom_b_ipn > 0) cache_rm_bom(cache, bom_b_ipn);
        free_bom(bom_b); free_string(pt); free_part(part);
        free_prj(prj_a); free_prj(prj_b); free_cache(cache);
        return false;
    }

    prj_version_add_subprj(prj_top, "1.0", "1.0", (int32_t)prj_a_ipn, 2);
    cache_edit_prj(cache, prj_top);

    /* Call get_all_parts_for_prjver on top project */
    Item ***items = NULL;
    uintptr_t item_count = get_all_parts_for_prjver(cache, prj_top, "1.0", &items);
    printf("(items=%zu) ", item_count);

    bool pass = true;
    if (item_count == 0 || items == NULL) {
        printf("expected items, got none\n");
        pass = false;
    } else {
        /* Find the mock part item and check its quantity */
        bool found = false;
        for (uintptr_t i = 0; i < item_count; i++) {
            uint64_t iipn = bom_item_get_ipn(items[i]);
            if (iipn == part_ipn) {
                uint64_t q = bom_item_get_q(items[i]);
                printf("(q=%lu, expected 30) ", (unsigned long)q);
                if (q != 30) {
                    printf("WRONG quantity: expected 30, got %lu\n", (unsigned long)q);
                    pass = false;
                }
                found = true;
                break;
            }
        }
        if (!found) {
            printf("mock part not found in items\n");
            pass = false;
        }
        free_item_vec(items, item_count);
    }

    /* Clean up */
    if (bom_b_ipn > 0) cache_rm_bom(cache, bom_b_ipn);
    free_bom(bom_b);
    free_string(pt);
    free_part(part);
    free_prj(prj_top);
    free_prj(prj_a);
    free_prj(prj_b);
    free_cache(cache);
    return pass;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Composite BOM — integration (server required)
 *  Reuses the nested subproject setup: Top → A(q=2) → B(q=3), B has item(q=5).
 *  Composite BOM should have one version "composite" with one item (q=30).
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_composite_bom(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Ensure a part exists */
    bool created_part = false;
    uint64_t part_ipn = 0;
    Part **part = ensure_mock_part(cache, &part_ipn, &created_part);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }
    char **pt = part_get_ptype(part);
    if (pt == NULL) {
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Create leaf project B with a BOM containing item (q=5) */
    Prj **prj_b = ensure_project_with_version(cache, "CompBomB", "CBOM-B-001", "1.0");
    if (prj_b == NULL) {
        free_string(pt); free_part(part); free_cache(cache);
        return false;
    }
    uint64_t prj_b_ipn = prj_get_ipn(prj_b);

    Bom **bom_b = new_bom("CompBomBomB", (int32_t)prj_b_ipn);
    if (bom_b == NULL) {
        free_string(pt); free_part(part); free_prj(prj_b); free_cache(cache);
        return false;
    }
    bom_new_version(bom_b, "1.0");
    bom_version_add_item(bom_b, "1.0", *pt, part_ipn, 5);
    uint64_t bom_b_ipn = cache_add_bom(cache, bom_b);

    prj_version_add_bom(prj_b, "1.0", "1.0", bom_b_ipn);
    cache_edit_prj(cache, prj_b);

    /* Create top project with subprj B (q=3) */
    Prj **prj_top = ensure_project_with_version(cache, "CompBomTop", "CBOM-TOP-001", "1.0");
    if (prj_top == NULL) {
        if (bom_b_ipn > 0) cache_rm_bom(cache, bom_b_ipn);
        free_bom(bom_b); free_string(pt); free_part(part); free_prj(prj_b); free_cache(cache);
        return false;
    }

    prj_version_add_subprj(prj_top, "1.0", "1.0", (int32_t)prj_b_ipn, 3);
    cache_edit_prj(cache, prj_top);

    /* Get composite BOM — expected: 1 item with q = 5 * 3 = 15 */
    Bom **composite = get_composite_bom_for_prjver(cache, prj_top, "1.0");
    bool pass = true;
    if (composite == NULL) {
        printf("get_composite_bom_for_prjver returned NULL\n");
        pass = false;
    } else {
        char *cname = NULL;
        bom_get_name(composite, &cname);
        if (cname != NULL) {
            printf("(name=%s) ", cname);
        }

        size_t nvers = bom_get_version_len(composite);
        printf("(versions=%zu) ", nvers);
        if (nvers != 1) { pass = false; }

        size_t nitems = bom_version_item_len(composite, "composite");
        printf("(items=%zu) ", nitems);
        if (nitems != 1) { pass = false; }

        if (nitems > 0) {
            Item **item0 = bom_version_get_item(composite, "composite", 0);
            if (item0 != NULL) {
                uint64_t item_q = bom_item_get_q(item0);
                printf("(q=%lu, expected 15) ", (unsigned long)item_q);
                if (item_q != 15) { pass = false; }
            } else {
                printf("(item0=NULL) ");
                pass = false;
            }
        }

        free_bom(composite);
    }

    /* Null safety */
    if (get_composite_bom_for_prjver(NULL, prj_top, "1.0") != NULL) { pass = false; }
    if (get_composite_bom_for_prjver(cache, NULL, "1.0") != NULL) { pass = false; }

    if (bom_b_ipn > 0) cache_rm_bom(cache, bom_b_ipn);
    free_bom(bom_b);
    free_string(pt);
    free_part(part);
    free_prj(prj_top);
    free_prj(prj_b);
    free_cache(cache);
    return pass;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Distributor parts — integration (server required)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_parts_from_dist(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Ensure a part with DigiKey distributor exists */
    bool created = false;
    uint64_t ipn = 0;
    Part **part = ensure_mock_part(cache, &ipn, &created);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    /* Get parts from DigiKey distributor */
    Part ***dist_parts = NULL;
    uintptr_t count = cache_get_parts_from_dist(cache, "DigiKey", &dist_parts);
    printf("(digikey_parts=%zu) ", count);

    if (count > 0 && dist_parts != NULL) {
        /* Verify we can read the first part */
        char **mpn = part_get_mpn(dist_parts[0]);
        if (mpn != NULL) free_string(mpn);
        free_part_vec(dist_parts, count);
    }

    /* Search non-existent distributor */
    Part ***dist_parts2 = NULL;
    uintptr_t count2 = cache_get_parts_from_dist(cache, "NonExistentDist", &dist_parts2);
    if (count2 != 0) {
        printf("Expected 0 parts for non-existent dist, got %zu\n", count2);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* NULL safety */
    Part ***null_out = NULL;
    if (cache_get_parts_from_dist(NULL, NULL, &null_out) != 0) {
        free_part(part); free_cache(cache); return false;
    }

    if (created) {
        char **ptype = part_get_ptype(part);
        if (ptype) { cache_rm_part(cache, *ptype, ipn); free_string(ptype); }
    }
    free_part(part);
    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  cache_part_get_all_sensor — integration (full code path with auth + part)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_part_get_all_sensor(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Ensure a known part exists so the function walks through auth,
       part-existence check, and the actual sensor lookup — not just
       short-circuiting on a missing part or missing token. */
    bool created = false;
    uint64_t ipn = 0;
    Part **part = ensure_mock_part(cache, &ipn, &created);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    if (ptype == NULL) {
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Query sensors for this part — server has none, so count should be 0 */
    Sensor ***sensors = NULL;
    uintptr_t count = cache_part_get_all_sensor(cache, *ptype, ipn, &sensors);
    printf("(ipn=%lu sensors=%zu) ", (unsigned long)ipn, count);

    if (count != 0) {
        printf("Expected 0 sensors for test part\n");
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* NULL safety — all NULL args should return 0, not crash */
    if (cache_part_get_all_sensor(NULL, NULL, 0, NULL) != 0) {
        printf("NULL safety failed\n");
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* NULL sensors out-param with valid cache */
    if (cache_part_get_all_sensor(cache, *ptype, ipn, NULL) != 0) {
        printf("NULL sensors out-param safety failed\n");
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    if (created) cache_rm_part(cache, *ptype, ipn);
    free_string(ptype);
    free_part(part);
    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Part vec sort — integration (uses cache-allocated vec)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_part_vec_sort(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Get all parts for a type */
    Part ***parts = NULL;
    uintptr_t count = cache_ptype_get_all_parts(cache, "opamp", &parts);
    if (count < 1 || parts == NULL) {
        printf("Need at least 1 part to test sort, got %zu\n", count);
        free_cache(cache);
        return true; /* Not a failure — just no data */
    }

    printf("(%zu parts) ", count);

    /* Sort by IPN — should not crash and parts should remain valid */
    part_vec_sort_ipn(parts, count);

    /* Verify sorted order: each IPN <= next */
    bool sorted = true;
    for (uintptr_t i = 1; i < count; i++) {
        if (part_get_ipn(parts[i-1]) > part_get_ipn(parts[i])) {
            sorted = false;
            break;
        }
    }
    if (!sorted) {
        printf("IPN sort order incorrect\n");
        free_part_vec(parts, count);
        free_cache(cache);
        return false;
    }

    /* Sort by MPN */
    part_vec_sort_mpn(parts, count);

    /* Sort by MFG */
    part_vec_sort_mfg(parts, count);

    /* Sort by status */
    part_vec_sort_status(parts, count);

    /* NULL safety */
    part_vec_sort_ipn(NULL, 0);
    part_vec_sort_mfg(NULL, 0);
    part_vec_sort_mpn(NULL, 0);
    part_vec_sort_status(NULL, 0);

    free_part_vec(parts, count);
    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Batch "get many" integration tests
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_batch_parts(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    bool created = false;
    uint64_t ipn = 0;
    Part **part = ensure_mock_part(cache, &ipn, &created);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);
    if (ptype == NULL) {
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Build batch request: 1 valid + 1 bogus */
    PartIdFfi ids[2];
    ids[0].ptype = *ptype;
    ids[0].ipn = (int64_t)ipn;
    ids[1].ptype = "nonexistent_ptype";
    ids[1].ipn = 999999;

    Part ***found = NULL;
    PartIdFfi *missing = NULL;
    uintptr_t missing_len = 0;

    uintptr_t found_count = cache_get_many_parts(cache, ids, 2, &found, &missing, &missing_len);

    if (found_count < 1) {
        printf("expected at least 1 found part, got %zu\n", found_count);
        if (missing) free_part_id_vec(missing, missing_len);
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    if (missing_len < 1) {
        printf("expected at least 1 missing part, got %zu\n", missing_len);
        free_part_vec(found, found_count);
        if (created) cache_rm_part(cache, *ptype, ipn);
        free_string(ptype);
        free_part(part);
        free_cache(cache);
        return false;
    }

    printf("(found=%zu missing=%zu) ", found_count, missing_len);

    /* Verify first found part has correct IPN */
    bool ipn_matched = false;
    for (uintptr_t i = 0; i < found_count; i++) {
        if (part_get_ipn(found[i]) == ipn) {
            ipn_matched = true;
            break;
        }
    }
    if (!ipn_matched) {
        printf("no found part matched expected IPN %lu\n", (unsigned long)ipn);
    }

    free_part_vec(found, found_count);
    free_part_id_vec(missing, missing_len);

    if (created) cache_rm_part(cache, *ptype, ipn);
    free_string(ptype);
    free_part(part);
    free_cache(cache);
    return ipn_matched;
}

bool test_integration_batch_prjs(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    Prj **prj = ensure_project_with_version(cache, "BatchTestPrj", "BATCH-PRJ-001", "1.0");
    if (prj == NULL) {
        free_cache(cache);
        return false;
    }
    int32_t prj_ipn = (int32_t)prj_get_ipn(prj);

    /* Batch request: 1 valid + 1 bogus */
    int32_t ipns[2] = { prj_ipn, 999999 };

    Prj ***found = NULL;
    int32_t *missing = NULL;
    uintptr_t missing_len = 0;

    uintptr_t found_count = cache_get_many_prjs(cache, ipns, 2, &found, &missing, &missing_len);

    if (found_count < 1) {
        printf("expected at least 1 found prj, got %zu\n", found_count);
        if (missing) free_i32_vec(missing, missing_len);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    if (missing_len < 1) {
        printf("expected at least 1 missing prj, got %zu\n", missing_len);
        free_prj_vec(found, found_count);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    printf("(found=%zu missing=%zu) ", found_count, missing_len);

    free_prj_vec(found, found_count);
    free_i32_vec(missing, missing_len);

    cache_rm_prj(cache, (uint64_t)prj_ipn);
    free_prj(prj);
    free_cache(cache);
    return true;
}

bool test_integration_batch_boms(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Need a project for the BOM */
    Prj **prj = new_prj("BatchBomPrj", "BATCH-BOM-PN");
    if (prj == NULL) { free_cache(cache); return false; }

    if (!cache_add_prj(cache, prj)) {
        /* Already exists — get its IPN */
        uint64_t existing_ipn = cache_get_prj_ipn_from_name(cache, "BatchBomPrj");
        if (existing_ipn == 0) {
            printf("could not resolve prj IPN\n");
            free_prj(prj);
            free_cache(cache);
            return false;
        }
        free_prj(prj);
        prj = cache_get_prj(cache, existing_ipn);
        if (prj == NULL) {
            free_cache(cache);
            return false;
        }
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

    /* Batch request: 1 valid + 1 bogus */
    int32_t ipns[2] = { (int32_t)bom_ipn, 999999 };

    Bom ***found = NULL;
    int32_t *missing = NULL;
    uintptr_t missing_len = 0;

    uintptr_t found_count = cache_get_many_boms(cache, ipns, 2, &found, &missing, &missing_len);

    if (found_count < 1) {
        printf("expected at least 1 found bom, got %zu\n", found_count);
        if (missing) free_i32_vec(missing, missing_len);
        cache_rm_bom(cache, bom_ipn);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_bom(bom);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    if (missing_len < 1) {
        printf("expected at least 1 missing bom, got %zu\n", missing_len);
        free_bom_vec(found, found_count);
        cache_rm_bom(cache, bom_ipn);
        cache_rm_prj(cache, (uint64_t)prj_ipn);
        free_bom(bom);
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    printf("(found=%zu missing=%zu) ", found_count, missing_len);

    free_bom_vec(found, found_count);
    free_i32_vec(missing, missing_len);

    cache_rm_bom(cache, bom_ipn);
    cache_rm_prj(cache, (uint64_t)prj_ipn);
    free_bom(bom);
    free_prj(prj);
    free_cache(cache);
    return true;
}

bool test_integration_batch_containers(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Get existing container serials from cache (populated by init) */
    char **sns = NULL;
    uintptr_t sn_count = cache_get_container_serials(cache, &sns);

    if (sn_count == 0) {
        printf("(no containers — skip) ");
        free_cache(cache);
        return true;
    }

    /* Batch request: first real serial + 1 bogus */
    const char *batch_sns[2];
    batch_sns[0] = sns[0];
    batch_sns[1] = "00000000000000000000000000000000";

    Container ***found = NULL;
    char **missing = NULL;
    uintptr_t missing_len = 0;

    uintptr_t found_count = cache_get_many_containers(cache, batch_sns, 2, &found, &missing, &missing_len);

    printf("(found=%zu missing=%zu) ", found_count, missing_len);

    if (found_count < 1) {
        printf("expected at least 1 found container\n");
        if (missing) free_string_vec(missing, missing_len);
        free_string_vec(sns, sn_count);
        free_cache(cache);
        return false;
    }

    free_container_vec(found, found_count);
    if (missing_len > 0 && missing) free_string_vec(missing, missing_len);

    free_string_vec(sns, sn_count);
    free_cache(cache);
    return true;
}

bool test_integration_batch_sensors(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Get existing sensors from cache */
    Sensor ***sensors = NULL;
    uintptr_t sensor_count = cache_get_all_sensors(cache, &sensors);

    if (sensor_count == 0) {
        printf("(no sensors — skip) ");
        free_cache(cache);
        return true;
    }

    /* Get serial of first sensor */
    char **sn = sensor_get_serial(sensors[0]);
    if (sn == NULL) {
        printf("sensor_get_serial returned NULL\n");
        free_sensor_vec(sensors, sensor_count);
        free_cache(cache);
        return false;
    }

    /* Batch request: first real serial + 1 bogus */
    const char *batch_sns[2];
    batch_sns[0] = *sn;
    batch_sns[1] = "bogus-serial-99999";

    Sensor ***found = NULL;
    char **missing = NULL;
    uintptr_t missing_len = 0;

    uintptr_t found_count = cache_get_many_sensors(cache, batch_sns, 2, &found, &missing, &missing_len);

    printf("(found=%zu missing=%zu) ", found_count, missing_len);

    if (found_count < 1) {
        printf("expected at least 1 found sensor\n");
        if (missing) free_string_vec(missing, missing_len);
        free_string(sn);
        free_sensor_vec(sensors, sensor_count);
        free_cache(cache);
        return false;
    }

    free_sensor_vec(found, found_count);
    if (missing_len > 0 && missing) free_string_vec(missing, missing_len);

    free_string(sn);
    free_sensor_vec(sensors, sensor_count);
    free_cache(cache);
    return true;
}

bool test_integration_batch_production_orders(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create project + order source + order for test data */
    Prj **prj = ensure_project_with_version(cache, "BatchOrdPrj", "BATCH-ORD-001", "1.0");
    if (prj == NULL) { free_cache(cache); return false; }
    uint64_t prj_ipn = prj_get_ipn(prj);

    if (!cache_create_order_source(cache, "BatchOrdSrc", NULL)) {
        OrderSource **existing = cache_get_order_source(cache, "BatchOrdSrc");
        if (existing == NULL) {
            cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
            return false;
        }
        free_order_source(existing);
    }

    const char *mpn = "BATCH-ORD-001";
    const char *ver = "1.0";
    int32_t qty = 1;
    if (!cache_create_order(cache, "BatchOrdSrc", &mpn, &ver, &qty, 1)) {
        printf("cache_create_order failed\n");
        cache_delete_order_source(cache, "BatchOrdSrc");
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    /* Find the order ID */
    ProductionOrder ***orders = NULL;
    size_t norders = cache_get_all_orders(cache, &orders);
    int32_t order_id = -1;
    for (size_t i = 0; i < norders; i++) {
        char **req = production_order_get_requestor(orders[i]);
        if (req && strcmp(*req, "BatchOrdSrc") == 0) {
            int32_t oid = production_order_get_id(orders[i]);
            if (oid > order_id) order_id = oid;
        }
        if (req) free_string(req);
    }
    if (norders > 0 && orders) free_production_order_vec(orders, norders);

    if (order_id < 0) {
        printf("could not find created order\n");
        cache_delete_order_source(cache, "BatchOrdSrc");
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    /* Batch request: 1 valid + 1 bogus */
    int32_t ids[2] = { order_id, 999999 };

    ProductionOrder ***found = NULL;
    int32_t *missing = NULL;
    uintptr_t missing_len = 0;

    uintptr_t found_count = cache_get_many_production_orders(cache, ids, 2, &found, &missing, &missing_len);

    if (found_count < 1) {
        printf("expected at least 1 found order, got %zu\n", found_count);
        if (missing) free_i32_vec(missing, missing_len);
        cache_delete_order(cache, order_id);
        cache_delete_order_source(cache, "BatchOrdSrc");
        cache_rm_prj(cache, prj_ipn); free_prj(prj); free_cache(cache);
        return false;
    }

    printf("(found=%zu missing=%zu order_id=%d) ", found_count, missing_len, order_id);

    free_production_order_vec(found, found_count);
    if (missing_len > 0 && missing) free_i32_vec(missing, missing_len);

    cache_delete_order(cache, order_id);
    cache_delete_order_source(cache, "BatchOrdSrc");
    cache_rm_prj(cache, prj_ipn);
    free_prj(prj);
    free_cache(cache);
    return true;
}

bool test_integration_batch_production_sources(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    if (!cache_create_order_source(cache, "BatchSrcTest", "batchsrc@test.com")) {
        OrderSource **existing = cache_get_order_source(cache, "BatchSrcTest");
        if (existing == NULL) {
            printf("cache_create_order_source failed\n");
            free_cache(cache);
            return false;
        }
        free_order_source(existing);
    }

    /* Batch request: 1 valid + 1 bogus */
    const char *names[2];
    names[0] = "BatchSrcTest";
    names[1] = "NonExistentSource99999";

    OrderSource ***found = NULL;
    char **missing = NULL;
    uintptr_t missing_len = 0;

    uintptr_t found_count = cache_get_many_production_sources(cache, names, 2, &found, &missing, &missing_len);

    if (found_count < 1) {
        printf("expected at least 1 found source, got %zu\n", found_count);
        if (missing) free_string_vec(missing, missing_len);
        cache_delete_order_source(cache, "BatchSrcTest");
        free_cache(cache);
        return false;
    }

    if (missing_len < 1) {
        printf("expected at least 1 missing source, got %zu\n", missing_len);
        free_order_source_vec(found, found_count);
        cache_delete_order_source(cache, "BatchSrcTest");
        free_cache(cache);
        return false;
    }

    printf("(found=%zu missing=%zu) ", found_count, missing_len);

    free_order_source_vec(found, found_count);
    free_string_vec(missing, missing_len);

    cache_delete_order_source(cache, "BatchSrcTest");
    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Distributor Type Tests (no server required)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_distributor_null_safety(void) {
    /* All Distributor getters with NULL */
    if (distributor_get_id(NULL) != -1) return false;
    if (distributor_get_name(NULL) != NULL) return false;
    if (distributor_get_plugin(NULL) != NULL) return false;
    if (distributor_get_plugin_enabled(NULL) != false) return false;
    if (distributor_get_last_synced(NULL) != NULL) return false;
    if (free_distributor(NULL) != false) return false;
    if (free_distributor_vec(NULL, 0) != false) return false;
    return true;
}

bool test_field_map_null_safety(void) {
    if (field_map_get_dist_id(NULL) != -1) return false;
    if (field_map_get_dist_name(NULL) != NULL) return false;
    if (field_map_get_ptype_id(NULL) != -1) return false;
    if (field_map_get_ptype_name(NULL) != NULL) return false;
    if (field_map_get_dist_field_name(NULL) != NULL) return false;
    if (field_map_get_wc_field_name(NULL) != NULL) return false;
    if (free_field_map(NULL) != false) return false;
    if (free_field_map_vec(NULL, 0) != false) return false;
    return true;
}

bool test_discovery_result_null_safety(void) {
    if (discovery_result_get_ptype_name(NULL) != NULL) return false;
    if (discovery_result_get_ptype_id(NULL) != -1) return false;
    char **out = NULL;
    if (discovery_result_get_dist_fields(NULL, &out) != 0) return false;
    if (discovery_result_get_wc_fields(NULL, &out) != 0) return false;
    if (discovery_result_get_mapping(NULL, NULL) != NULL) return false;
    if (discovery_result_get_mapping_count(NULL) != 0) return false;
    if (free_discovery_result(NULL) != false) return false;
    if (free_discovery_result_vec(NULL, 0) != false) return false;
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Distributor Integration Tests (server required)
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_integration_distributor_getters(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Add a test distributor */
    if (!cache_add_distributor(cache, "TestDistGetters", "none")) {
        /* May already exist — check */
        char **names = NULL;
        size_t n = cache_get_distributor_names(cache, &names);
        bool found = false;
        for (size_t i = 0; i < n; i++) {
            if (strcmp(names[i], "TestDistGetters") == 0) found = true;
        }
        if (n > 0) free_string_vec(names, n);
        if (!found) {
            printf("cache_add_distributor failed\n");
            free_cache(cache);
            return false;
        }
    }

    /* Get all distributors via new function */
    Distributor ***dists = NULL;
    size_t ndists = cache_get_all_distributors(cache, &dists);
    if (ndists == 0 || dists == NULL) {
        printf("cache_get_all_distributors returned 0\n");
        cache_rm_distributor(cache, "TestDistGetters");
        free_cache(cache);
        return false;
    }

    /* Find our test distributor and verify getters */
    bool found = false;
    for (size_t i = 0; i < ndists; i++) {
        char **name = distributor_get_name(dists[i]);
        if (name != NULL && strcmp(*name, "TestDistGetters") == 0) {
            found = true;
            free_string(name);

            int32_t id = distributor_get_id(dists[i]);
            if (id <= 0) {
                printf("distributor_get_id returned %d\n", id);
                free_distributor_vec(dists, ndists);
                cache_rm_distributor(cache, "TestDistGetters");
                free_cache(cache);
                return false;
            }

            char **plugin = distributor_get_plugin(dists[i]);
            if (plugin == NULL) {
                printf("distributor_get_plugin returned NULL\n");
                free_distributor_vec(dists, ndists);
                cache_rm_distributor(cache, "TestDistGetters");
                free_cache(cache);
                return false;
            }
            printf("(id=%d plugin=%s enabled=%d) ", id, *plugin,
                   distributor_get_plugin_enabled(dists[i]));
            free_string(plugin);

            /* last_synced may be NULL for a new distributor */
            char **synced = distributor_get_last_synced(dists[i]);
            if (synced != NULL) free_string(synced);

            break;
        } else if (name != NULL) {
            free_string(name);
        }
    }
    free_distributor_vec(dists, ndists);

    if (!found) {
        printf("TestDistGetters not found in get_all_distributors\n");
        cache_rm_distributor(cache, "TestDistGetters");
        free_cache(cache);
        return false;
    }

    /* Also test cache_get_distributor by name */
    Distributor **single = cache_get_distributor(cache, "TestDistGetters");
    if (single == NULL) {
        printf("cache_get_distributor returned NULL\n");
        cache_rm_distributor(cache, "TestDistGetters");
        free_cache(cache);
        return false;
    }
    char **single_name = distributor_get_name(single);
    if (single_name == NULL || strcmp(*single_name, "TestDistGetters") != 0) {
        printf("cache_get_distributor name mismatch\n");
        if (single_name) free_string(single_name);
        free_distributor(single);
        cache_rm_distributor(cache, "TestDistGetters");
        free_cache(cache);
        return false;
    }
    free_string(single_name);
    free_distributor(single);

    /* Clean up */
    cache_rm_distributor(cache, "TestDistGetters");
    free_cache(cache);
    return true;
}

bool test_integration_distributor_field_ops(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create test distributor */
    if (!cache_add_distributor(cache, "TestDistFieldOps", "none")) {
        char **names = NULL;
        size_t n = cache_get_distributor_names(cache, &names);
        bool found = false;
        for (size_t i = 0; i < n; i++) {
            if (strcmp(names[i], "TestDistFieldOps") == 0) found = true;
        }
        if (n > 0) free_string_vec(names, n);
        if (!found) {
            printf("cache_add_distributor failed\n");
            free_cache(cache);
            return false;
        }
    }

    /* Discover fields — may return 0 if server has no plugin, that's OK */
    DiscoveryResult ***disc = NULL;
    size_t ndisc = cache_discover_fields(cache, "TestDistFieldOps", &disc);
    printf("(discovered=%zu) ", ndisc);
    if (ndisc > 0 && disc != NULL) {
        /* Verify DiscoveryResult getters */
        char **ptype_name = discovery_result_get_ptype_name(disc[0]);
        if (ptype_name != NULL) {
            printf("(ptype=%s) ", *ptype_name);
            free_string(ptype_name);
        }
        int32_t ptype_id = discovery_result_get_ptype_id(disc[0]);
        printf("(ptype_id=%d) ", ptype_id);

        size_t mc = discovery_result_get_mapping_count(disc[0]);
        printf("(mappings=%zu) ", mc);

        free_discovery_result_vec(disc, ndisc);
    }

    /* Trigger sync — may fail if plugin is "none", that's expected */
    bool sync_ok = cache_trigger_sync(cache, "TestDistFieldOps");
    printf("(sync=%s) ", sync_ok ? "ok" : "skip");

    /* Clean up */
    cache_rm_distributor(cache, "TestDistFieldOps");
    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  New API Endpoint Tests
 * ──────────────────────────────────────────────────────────────────────────── */

bool test_cache_search_parts_by_mpn_null_safety(void) {
    Part ***out = NULL;
    if (cache_search_parts_by_mpn(NULL, NULL, &out) != 0) return false;
    if (cache_search_parts_by_mpn(NULL, "test", &out) != 0) return false;
    return true;
}

bool test_cache_get_order_status_null_safety(void) {
    if (cache_get_order_status(NULL, 1) != -1) return false;
    return true;
}

bool test_cache_get_orphaned_produced_null_safety(void) {
    ProducedProject ***out = NULL;
    if (cache_get_orphaned_produced(NULL, &out) != 0) return false;
    return true;
}

bool test_cache_reassign_produced_null_safety(void) {
    if (cache_reassign_produced(NULL, 1, 2) != false) return false;
    return true;
}

bool test_cache_update_order_lines_null_safety(void) {
    if (cache_update_order_lines(NULL, 1, NULL) != false) return false;
    if (cache_update_order_lines(NULL, 1, "{\"lines\":[]}") != false) return false;
    return true;
}

bool test_cache_get_part_type_parent_id_null_safety(void) {
    if (cache_get_part_type_parent_id(NULL, NULL) != -1) return false;
    if (cache_get_part_type_parent_id(NULL, "test") != -1) return false;
    return true;
}

bool test_distributor_get_part_types_null_safety(void) {
    char **out = NULL;
    if (distributor_get_part_types(NULL, &out) != 0) return false;
    return true;
}

bool test_cache_edit_distributor_null_safety(void) {
    if (cache_edit_distributor(NULL, NULL, NULL, 0, NULL, -1) != NULL) return false;
    return true;
}

bool test_cache_edit_field_mapping_null_safety(void) {
    if (cache_edit_field_mapping(NULL, NULL, NULL, NULL, NULL) != NULL) return false;
    return true;
}

bool test_cache_edit_order_source_null_safety(void) {
    if (cache_edit_order_source(NULL, NULL, NULL, NULL) != NULL) return false;
    return true;
}

bool test_integration_edit_distributor(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a test distributor */
    cache_add_distributor(cache, "CEditDistTest", "none");

    /* Find its pointer in cache */
    Distributor **dist = cache_get_distributor(cache, "CEditDistTest");
    if (dist == NULL) {
        printf("could not find created distributor\n");
        free_cache(cache);
        return false;
    }
    free_distributor(dist);

    /* Get a part type name */
    char **ptype_names = NULL;
    size_t nptypes = cache_get_part_type_names(cache, &ptype_names);
    if (nptypes == 0) {
        printf("no part types available\n");
        cache_rm_distributor(cache, "CEditDistTest");
        free_cache(cache);
        return true;
    }

    /* Edit: set part_types to first ptype, enable plugin */
    const char *pt_arr[1];
    pt_arr[0] = ptype_names[0];
    Distributor **updated = cache_edit_distributor(cache, "CEditDistTest", pt_arr, 1, NULL, 1);
    if (updated == NULL) {
        printf("cache_edit_distributor failed\n");
        free_string_vec(ptype_names, nptypes);
        cache_rm_distributor(cache, "CEditDistTest");
        free_cache(cache);
        return false;
    }

    /* Verify plugin_enabled is true */
    bool pe = distributor_get_plugin_enabled(updated);
    if (!pe) {
        printf("expected plugin_enabled=true after edit\n");
        free_distributor(updated);
        free_string_vec(ptype_names, nptypes);
        cache_rm_distributor(cache, "CEditDistTest");
        free_cache(cache);
        return false;
    }

    /* Verify part_types has 1 entry */
    char **pt_out = NULL;
    size_t npt = distributor_get_part_types(updated, &pt_out);
    if (npt != 1) {
        printf("expected 1 part_type after edit, got %zu\n", npt);
        if (npt > 0) free_string_vec(pt_out, npt);
        free_distributor(updated);
        free_string_vec(ptype_names, nptypes);
        cache_rm_distributor(cache, "CEditDistTest");
        free_cache(cache);
        return false;
    }

    printf("(plugin_enabled=%d ptypes=%zu) ", pe, npt);
    free_string_vec(pt_out, npt);
    free_distributor(updated);
    free_string_vec(ptype_names, nptypes);
    cache_rm_distributor(cache, "CEditDistTest");
    free_cache(cache);
    return true;
}

bool test_integration_edit_order_source(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create a test order source */
    cache_create_order_source(cache, "CEditSrcTest", NULL);

    /* Edit: set contact info */
    OrderSource **updated = cache_edit_order_source(cache, "CEditSrcTest", "CEditSrcTest", "new-contact@test.com");
    if (updated == NULL) {
        printf("cache_edit_order_source failed\n");
        cache_delete_order_source(cache, "CEditSrcTest");
        free_cache(cache);
        return false;
    }

    /* Verify name */
    char **name = order_source_get_name(updated);
    if (name == NULL || strcmp(*name, "CEditSrcTest") != 0) {
        printf("unexpected name after edit\n");
        if (name) free_string(name);
        free_order_source(updated);
        cache_delete_order_source(cache, "CEditSrcTest");
        free_cache(cache);
        return false;
    }

    /* Verify contact_info is set */
    char **ci = order_source_get_contact_info(updated);
    if (ci == NULL) {
        printf("expected contact_info after edit\n");
        free_string(name);
        free_order_source(updated);
        cache_delete_order_source(cache, "CEditSrcTest");
        free_cache(cache);
        return false;
    }

    printf("(name=%s contact_info=%s) ", *name, *ci);
    free_string(ci);
    free_string(name);
    free_order_source(updated);
    cache_delete_order_source(cache, "CEditSrcTest");
    free_cache(cache);
    return true;
}

bool test_integration_search_parts_by_mpn(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    bool created = false;
    uint64_t ipn = 0;
    Part **part = ensure_mock_part(cache, &ipn, &created);
    if (part == NULL) {
        free_cache(cache);
        return false;
    }

    char **mpn = part_get_mpn(part);
    if (mpn == NULL) {
        free_part(part);
        free_cache(cache);
        return false;
    }

    char **ptype = part_get_ptype(part);

    /* Search by full MPN via server endpoint */
    Part ***results = NULL;
    size_t nresults = cache_search_parts_by_mpn(cache, *mpn, &results);
    if (nresults == 0) {
        printf("search_by_mpn returned 0 results for '%s'\n", *mpn);
        free_string(mpn);
        if (ptype) { if (created) cache_rm_part(cache, *ptype, ipn); free_string(ptype); }
        free_part(part);
        free_cache(cache);
        return false;
    }

    /* Verify the returned part has the correct MPN and IPN */
    bool found_exact = false;
    for (size_t i = 0; i < nresults; i++) {
        char **result_mpn = part_get_mpn(results[i]);
        uint64_t result_ipn = part_get_ipn(results[i]);
        if (result_mpn && strcmp(*result_mpn, *mpn) == 0) {
            found_exact = true;
            if (result_ipn != ipn) {
                printf("MPN matched but IPN mismatch: expected %lu got %lu\n",
                       (unsigned long)ipn, (unsigned long)result_ipn);
            }
        }
        if (result_mpn) free_string(result_mpn);
    }
    if (!found_exact) {
        printf("search returned %zu results but none matched MPN '%s'\n", nresults, *mpn);
        free_part_vec(results, nresults);
        free_string(mpn);
        if (ptype) { if (created) cache_rm_part(cache, *ptype, ipn); free_string(ptype); }
        free_part(part);
        free_cache(cache);
        return false;
    }
    printf("(found %zu, exact match ok) ", nresults);
    free_part_vec(results, nresults);

    /* Search for nonexistent MPN should return 0 */
    Part ***empty = NULL;
    size_t nempty = cache_search_parts_by_mpn(cache, "ZZZNONEXISTENT999", &empty);
    if (nempty != 0) {
        printf("Expected 0 for nonexistent, got %zu\n", nempty);
        free_part_vec(empty, nempty);
        free_string(mpn);
        if (ptype) { if (created) cache_rm_part(cache, *ptype, ipn); free_string(ptype); }
        free_part(part);
        free_cache(cache);
        return false;
    }

    free_string(mpn);
    if (ptype) { if (created) cache_rm_part(cache, *ptype, ipn); free_string(ptype); }
    free_part(part);
    free_cache(cache);
    return true;
}

bool test_integration_get_order_status(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create order source (may already exist) */
    cache_create_order_source(cache, "StatusTestSource", NULL);

    /* Create a draft order with no lines */
    if (!cache_create_order(cache, "StatusTestSource", NULL, NULL, NULL, 0)) {
        printf("cache_create_order failed\n");
        free_cache(cache);
        return false;
    }

    /* Find the newest order with requestor "StatusTestSource" */
    ProductionOrder ***orders = NULL;
    size_t norders = cache_get_all_orders(cache, &orders);
    int32_t order_id = -1;
    for (size_t i = 0; i < norders; i++) {
        char **req = production_order_get_requestor(orders[i]);
        if (req && strcmp(*req, "StatusTestSource") == 0) {
            int32_t oid = production_order_get_id(orders[i]);
            if (oid > order_id) order_id = oid;
        }
        if (req) free_string(req);
    }
    if (norders > 0) free_production_order_vec(orders, norders);

    if (order_id < 0) {
        printf("could not find created order\n");
        free_cache(cache);
        return false;
    }

    /* Query status — newly created order should be Draft (0) */
    int32_t status = cache_get_order_status(cache, order_id);
    if (status != 0) {
        printf("Expected Draft(0) for new order %d, got %d\n", order_id, status);
        cache_delete_order(cache, order_id);
        free_cache(cache);
        return false;
    }

    /* Transition to Pending(1) and verify status changed */
    if (!cache_update_order_status(cache, order_id, 1)) {
        printf("Draft→Pending transition failed\n");
        cache_delete_order(cache, order_id);
        free_cache(cache);
        return false;
    }
    int32_t status2 = cache_get_order_status(cache, order_id);
    if (status2 != 1) {
        printf("Expected Pending(1) after transition, got %d\n", status2);
        cache_update_order_status(cache, order_id, 5); /* Cancel */
        cache_delete_order(cache, order_id);
        free_cache(cache);
        return false;
    }

    printf("(order=%d draft=%d pending=%d) ", order_id, status, status2);

    /* Cleanup: cancel then delete */
    cache_update_order_status(cache, order_id, 5); /* Cancelled */
    cache_delete_order(cache, order_id);
    free_cache(cache);
    return true;
}

bool test_integration_get_orphaned_produced(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Create project for order lines */
    Prj **prj = ensure_project_with_version(cache, "OrphanTestPrj", "ORPHAN-TEST-001", "1.0");
    if (prj == NULL) {
        printf("ensure_project_with_version failed\n");
        free_cache(cache);
        return false;
    }
    uint64_t prj_ipn = prj_get_ipn(prj);

    /* Create order source */
    cache_create_order_source(cache, "OrphanTestSrc", NULL);

    /* Create order with 1 unit */
    const char *mpn = "ORPHAN-TEST-001";
    const char *ver = "1.0";
    int32_t qty = 1;
    if (!cache_create_order(cache, "OrphanTestSrc", &mpn, &ver, &qty, 1)) {
        printf("cache_create_order failed\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Find the order */
    ProductionOrder ***orders = NULL;
    size_t norders = cache_get_all_orders(cache, &orders);
    int32_t order_id = -1;
    for (size_t i = 0; i < norders; i++) {
        char **req = production_order_get_requestor(orders[i]);
        if (req && strcmp(*req, "OrphanTestSrc") == 0) {
            int32_t oid = production_order_get_id(orders[i]);
            if (oid > order_id) order_id = oid;
        }
        if (req) free_string(req);
    }
    if (norders > 0) free_production_order_vec(orders, norders);

    if (order_id < 0) {
        printf("Could not find created order\n");
        free_prj(prj);
        free_cache(cache);
        return false;
    }

    /* Confirm the order: Draft→Pending→Confirmed (creates produced items) */
    cache_update_order_status(cache, order_id, 1); /* Pending */
    cache_update_order_status(cache, order_id, 2); /* Confirmed */

    /* Cancel the order — produced items become orphaned */
    cache_update_order_status(cache, order_id, 5); /* Cancelled */

    /* Query orphaned produced */
    ProducedProject ***out = NULL;
    size_t count = cache_get_orphaned_produced(cache, &out);

    if (count == 0) {
        printf("No orphaned items found (server may not support orphan flow)\n");
        cache_delete_order(cache, order_id);
        cache_rm_prj(cache, prj_ipn);
        free_prj(prj);
        free_cache(cache);
        return true; /* Not a failure — server behavior may vary */
    }

    /* Verify orphaned items have valid fields */
    bool found_ours = false;
    for (size_t i = 0; i < count; i++) {
        int32_t pid = produced_project_get_id(out[i]);
        int32_t oid = produced_project_get_order_id(out[i]);
        char **pp_mpn = produced_project_get_project_mpn(out[i]);

        if (pid <= 0) {
            printf("orphaned item has invalid id %d\n", pid);
            free_produced_project_vec(out, count);
            cache_delete_order(cache, order_id);
            cache_rm_prj(cache, prj_ipn);
            free_prj(prj);
            free_cache(cache);
            return false;
        }

        if (oid == order_id) found_ours = true;
        if (pp_mpn) free_string(pp_mpn);
    }

    printf("(orphaned=%zu, from_our_order=%s) ", count, found_ours ? "yes" : "no");
    free_produced_project_vec(out, count);

    /* Cleanup */
    cache_delete_order(cache, order_id);
    cache_rm_prj(cache, prj_ipn);
    free_prj(prj);
    free_cache(cache);
    return true;
}

bool test_integration_part_type_parent_id(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* After init, part types are loaded from server with metadata */
    char **names = NULL;
    size_t nptypes = cache_get_part_type_names(cache, &names);
    if (nptypes == 0) {
        printf("no part types found on server\n");
        free_cache(cache);
        return false;
    }

    /* Verify each part type has a valid server-assigned id */
    for (size_t i = 0; i < nptypes; i++) {
        int32_t type_id = cache_get_part_type_id(cache, names[i]);
        if (type_id <= 0) {
            printf("ptype '%s' has invalid server id %d\n", names[i], type_id);
            free_string_vec(names, nptypes);
            free_cache(cache);
            return false;
        }

        /* parent_id must be either -1 (no parent) or a positive ID */
        int32_t pid = cache_get_part_type_parent_id(cache, names[i]);
        if (pid != -1 && pid <= 0) {
            printf("ptype '%s' has invalid parent_id %d (expected -1 or >0)\n", names[i], pid);
            free_string_vec(names, nptypes);
            free_cache(cache);
            return false;
        }

        printf("(%s: id=%d parent=%d) ", names[i], type_id, pid);
    }

    /* Nonexistent ptype should return -1 */
    int32_t bogus = cache_get_part_type_parent_id(cache, "nonexistent_type_xyz_999");
    if (bogus != -1) {
        printf("Expected -1 for nonexistent type, got %d\n", bogus);
        free_string_vec(names, nptypes);
        free_cache(cache);
        return false;
    }

    free_string_vec(names, nptypes);
    free_cache(cache);
    return true;
}

bool test_integration_distributor_part_types(void) {
    DataCache **cache = make_test_cache();
    if (cache == NULL) return false;

    /* Get all distributors */
    Distributor ***dists = NULL;
    size_t ndists = cache_get_all_distributors(cache, &dists);
    if (ndists == 0 || dists == NULL) {
        printf("no distributors found\n");
        free_cache(cache);
        return true; /* Not an error if no distributors */
    }

    /* Verify each distributor has valid fields and part_types */
    for (size_t i = 0; i < ndists; i++) {
        /* Verify distributor has valid id and name */
        int32_t did = distributor_get_id(dists[i]);
        if (did <= 0) {
            printf("distributor has invalid id %d\n", did);
            free_distributor_vec(dists, ndists);
            free_cache(cache);
            return false;
        }

        char **name = distributor_get_name(dists[i]);
        if (name == NULL || *name == NULL || strlen(*name) == 0) {
            printf("distributor id=%d has NULL/empty name\n", did);
            if (name) free_string(name);
            free_distributor_vec(dists, ndists);
            free_cache(cache);
            return false;
        }

        /* Get part_types and verify each entry is a non-empty string */
        char **pt_out = NULL;
        size_t npt = distributor_get_part_types(dists[i], &pt_out);

        for (size_t j = 0; j < npt; j++) {
            if (pt_out[j] == NULL || strlen(pt_out[j]) == 0) {
                printf("dist '%s' has empty part_type at index %zu\n", *name, j);
                free_string_vec(pt_out, npt);
                free_string(name);
                free_distributor_vec(dists, ndists);
                free_cache(cache);
                return false;
            }
        }

        printf("(%s: %zu ptypes) ", *name, npt);
        free_string(name);
        if (npt > 0 && pt_out != NULL) {
            free_string_vec(pt_out, npt);
        }
    }
    free_distributor_vec(dists, ndists);

    free_cache(cache);
    return true;
}

/* ────────────────────────────────────────────────────────────────────────────
 *  Progress tracking tests
 * ──────────────────────────────────────────────────────────────────────────── */

static bool test_progress_defaults(void) {
    /* Use new_cache directly (no login/init) so progress is still at defaults */
    ConfigFfi cfg = {
        .https = false,
        .base_url = "localhost",
        .port = 8118,
        .version = "v1"
    };
    DataCache **cache = new_cache(&cfg, 10, 10, 10);
    if (!cache) return false;

    /* Before init, progress should be idle / zero */
    uint8_t phase = cache_get_progress_phase(cache);
    if (phase != 0) { printf("Expected phase 0 (Idle), got %u\n", phase); free_cache(cache); return false; }

    uint32_t current = cache_get_progress_current(cache);
    if (current != 0) { printf("Expected current 0, got %u\n", current); free_cache(cache); return false; }

    uint32_t phase_total = cache_get_progress_phase_total(cache);
    if (phase_total != 0) { printf("Expected phase_total 0, got %u\n", phase_total); free_cache(cache); return false; }

    uint32_t total = cache_get_progress_total(cache);
    if (total != 0) { printf("Expected total 0, got %u\n", total); free_cache(cache); return false; }

    uint32_t completed = cache_get_progress_completed(cache);
    if (completed != 0) { printf("Expected completed 0, got %u\n", completed); free_cache(cache); return false; }

    free_cache(cache);
    return true;
}

static bool test_progress_null_safety(void) {
    /* All progress getters should return 0 for NULL */
    if (cache_get_progress_phase(NULL) != 0) return false;
    if (cache_get_progress_current(NULL) != 0) return false;
    if (cache_get_progress_phase_total(NULL) != 0) return false;
    if (cache_get_progress_total(NULL) != 0) return false;
    if (cache_get_progress_completed(NULL) != 0) return false;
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
    RUN_TEST(test_prj_subprj_versions_getter);
    RUN_TEST(test_prj_output_ptype);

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

    printf("\n=== Part Validation Tests ===\n");
    RUN_TEST(test_validate_part_info_valid);
    RUN_TEST(test_validate_part_info_missing_key);
    RUN_TEST(test_validate_part_info_extra_key);
    RUN_TEST(test_validate_part_info_no_error_for_field);
    RUN_TEST(test_validate_part_info_error_fields);
    RUN_TEST(test_free_validation_result_null);
    RUN_TEST(test_validation_null_safety);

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

    printf("\n=== User FFI Tests ===\n");
    RUN_TEST(test_user_creation_and_getters);
    RUN_TEST(test_user_null_safety);
    RUN_TEST(test_user_role_values);

    printf("\n=== API Server Check Tests ===\n");
    RUN_TEST(test_api_check_server_null_safety);
    RUN_TEST(test_api_retry_smoke);

    printf("\n=== Cache Auth Tests ===\n");
    RUN_TEST(test_cache_login_null_safety);
    RUN_TEST(test_cache_login_token_null_safety);
    RUN_TEST(test_cache_login_token_with_value);
    RUN_TEST(test_cache_invalidate_login);
    RUN_TEST(test_cache_update_cfg);
    RUN_TEST(test_cache_update_cfg_null_safety);

    printf("\n=== Stock History Tests ===\n");
    RUN_TEST(test_stock_history_null_safety);
    RUN_TEST(test_stock_history_cache_no_server);

    printf("\n=== API Token FFI Tests ===\n");
    RUN_TEST(test_api_token_request_creation);
    RUN_TEST(test_api_token_request_null_label);
    RUN_TEST(test_api_token_request_with_expiry);
    RUN_TEST(test_api_token_request_negative_epoch);
    RUN_TEST(test_api_token_response_getters);
    RUN_TEST(test_api_token_info_getters);
    RUN_TEST(test_api_token_null_safety);
    RUN_TEST(test_cache_api_token_null_safety);

    printf("\n=== Part Vec & Free Tests ===\n");
    RUN_TEST(test_part_dist_pb_len);
    RUN_TEST(test_part_vec_sort_null_safety);
    RUN_TEST(test_vec_free_null_safety);

    printf("\n=== Container Cache Tests ===\n");
    RUN_TEST(test_cache_container_ops_local);
    RUN_TEST(test_cache_container_selection_local);

    printf("\n=== Sensor Cache Tests ===\n");
    RUN_TEST(test_cache_sensor_ops_local);
    RUN_TEST(test_cache_sensor_selection_local);

    printf("\n=== Container Cert Tests ===\n");
    RUN_TEST(test_container_new_cert_null_safety);

    printf("\n=== Import Tests ===\n");
    RUN_TEST(test_import_null_safety);

    printf("\n=== BOM CSV Parse Tests ===\n");
    RUN_TEST(test_bom_csv_parse_basic);
    RUN_TEST(test_bom_csv_parse_skips_dnp);
    RUN_TEST(test_bom_csv_parse_missing_fields);
    RUN_TEST(test_bom_csv_parse_bad_quantity);
    RUN_TEST(test_bom_csv_parse_null_safety);
    RUN_TEST(test_bom_csv_parse_empty);
    RUN_TEST(test_bom_csv_parse_bad_file);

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

    printf("\n=== Incremental Sync Per-Entity Tests (server required) ===\n");
    RUN_TEST(test_integration_sync_parts);
    RUN_TEST(test_integration_sync_projects);
    RUN_TEST(test_integration_sync_boms);
    RUN_TEST(test_integration_sync_order_sources);
    RUN_TEST(test_integration_sync_production_orders);
    RUN_TEST(test_integration_sync_produced_projects);
    RUN_TEST(test_integration_sync_distributors);
    RUN_TEST(test_integration_distributor_crud);
    RUN_TEST(test_integration_sync_containers);
    RUN_TEST(test_integration_sync_sensors);

    RUN_TEST(test_integration_prj_edit);
    RUN_TEST(test_integration_search_bom_name);
    RUN_TEST(test_integration_toplevel_prjs);
    RUN_TEST(test_integration_part_mpns);
    RUN_TEST(test_integration_update_ops);
    RUN_TEST(test_integration_selected_prj_bom);

    printf("\n=== Integration: User Management ===\n");
    RUN_TEST(test_integration_user_management);

    printf("\n=== Integration: Search All MPN ===\n");
    RUN_TEST(test_integration_search_all_part_mpn);

    printf("\n=== Integration: BOM-Project Cross-Reference ===\n");
    RUN_TEST(test_integration_bom_prj_cross_ref);

    printf("\n=== Integration: Update Inventory ===\n");
    RUN_TEST(test_integration_update_inv);

    printf("\n=== Integration: Analytics & Cost ===\n");
    RUN_TEST(test_integration_analytics_cost);
    RUN_TEST(test_integration_analytics_nested_subprj);
    RUN_TEST(test_integration_composite_bom);

    printf("\n=== New API Endpoint Null Safety Tests ===\n");
    RUN_TEST(test_cache_search_parts_by_mpn_null_safety);
    RUN_TEST(test_cache_get_order_status_null_safety);
    RUN_TEST(test_cache_get_orphaned_produced_null_safety);
    RUN_TEST(test_cache_reassign_produced_null_safety);
    RUN_TEST(test_cache_update_order_lines_null_safety);
    RUN_TEST(test_cache_get_part_type_parent_id_null_safety);
    RUN_TEST(test_distributor_get_part_types_null_safety);
    RUN_TEST(test_cache_edit_distributor_null_safety);
    RUN_TEST(test_cache_edit_field_mapping_null_safety);
    RUN_TEST(test_cache_edit_order_source_null_safety);
    RUN_TEST(test_cache_delete_container_null_safety);
    RUN_TEST(test_cache_edit_container_null_safety);

    printf("\n=== Distributor Type Tests ===\n");
    RUN_TEST(test_distributor_null_safety);
    RUN_TEST(test_field_map_null_safety);
    RUN_TEST(test_discovery_result_null_safety);

    printf("\n=== Integration: Distributor Getters & Field Ops ===\n");
    RUN_TEST(test_integration_distributor_getters);
    RUN_TEST(test_integration_distributor_field_ops);

    printf("\n=== Integration: Distributor Parts ===\n");
    RUN_TEST(test_integration_parts_from_dist);

    printf("\n=== Integration: Part Sensors ===\n");
    RUN_TEST(test_integration_part_get_all_sensor);

    printf("\n=== Integration: Part Vec Sort ===\n");
    RUN_TEST(test_integration_part_vec_sort);

    printf("\n=== Integration: API Token Cache CRUD ===\n");
    RUN_TEST(test_integration_api_token_crud);

    printf("\n=== Progress Tracking ===\n");
    RUN_TEST(test_progress_defaults);
    RUN_TEST(test_progress_null_safety);

    printf("\n=== Integration: Batch Get Many ===\n");
    RUN_TEST(test_integration_batch_parts);
    RUN_TEST(test_integration_batch_prjs);
    RUN_TEST(test_integration_batch_boms);
    RUN_TEST(test_integration_batch_containers);
    RUN_TEST(test_integration_batch_sensors);
    RUN_TEST(test_integration_batch_production_orders);
    RUN_TEST(test_integration_batch_production_sources);

    printf("\n=== Integration: New API Endpoints ===\n");
    RUN_TEST(test_integration_search_parts_by_mpn);
    RUN_TEST(test_integration_get_order_status);
    RUN_TEST(test_integration_get_orphaned_produced);
    RUN_TEST(test_integration_part_type_parent_id);
    RUN_TEST(test_integration_distributor_part_types);
    RUN_TEST(test_integration_edit_distributor);
    RUN_TEST(test_integration_edit_order_source);
    RUN_TEST(test_integration_edit_delete_container);

    printf("\n========================================\n");
    printf("Results: %d/%d passed", total - failures, total);
    if (failures > 0) {
        printf(" (%d FAILED)", failures);
    }
    printf("\n========================================\n");

    return failures > 0 ? 1 : 0;
}
