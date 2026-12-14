#ifndef HAND_MOTION_H
#define HAND_MOTION_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

typedef struct hm_handle hm_handle;
enum hm_clip {
    HM_STUDY, HM_GRIP, HM_OPPOSITION, HM_THUMB_AROUND, HM_TYPING,
    HM_WRITING, HM_PHONE, HM_PIANO, HM_PADS, HM_MIXER, HM_WAVE
};
enum hm_side { HM_LEFT, HM_RIGHT };
enum hm_detail { HM_PREVIEW=1, HM_STUDIO, HM_HIGH };
typedef struct { float position[3], normal[3], rest_palm[4]; } hm_vertex;
typedef struct {
    const hm_vertex *vertices;
    size_t vertex_count;
    const uint32_t *indices;
    size_t index_count; /* 3 per triangle, local to this hand */
    const float *joints; /* [5][4][3], thumb first, mm */
} hm_view;
typedef struct {
    double angles[5][3]; /* thumb first, proximal to distal, radians in [-pi,pi] */
    double wrist, roll, spread, opposition; /* normalized [-1,1] */
} hm_pose_input;

/* ABI 1. One caller at a time per live handle. Destroy exactly once.
   Non-null pointers must be valid, aligned and non-overlapping.
   hm_create returns NULL on failure. hm_destroy(NULL) is allowed. */
uint32_t hm_abi_version(void);
hm_handle *hm_create(uint32_t detail);
void hm_destroy(hm_handle *h);
/* 1 on success, 0 on invalid input / missing hand (old views preserved).
   Wrinkles in [0,1.5]. A successful sample or pose replaces the entire frame. */
int32_t hm_sample(hm_handle *h, uint32_t clip, double seconds, double wrinkles);
int32_t hm_pose(hm_handle *h, uint32_t side, const hm_pose_input *pose, double wrinkles);
/* Borrowed read-only until next successful sample, pose, or destruction.
   Finish all reads before mutating the same handle. */
int32_t hm_hand(const hm_handle *h, uint32_t side, hm_view *out);

#ifdef __cplusplus
}
#endif
#endif
