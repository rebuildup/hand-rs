#include "hand_motion.h"
#include <assert.h>
#include <math.h>
#include <stdio.h>

_Static_assert(sizeof(hm_vertex)==40 && offsetof(hm_vertex,rest_palm)==24,"vertex layout");

int main(void) {
    assert(hm_abi_version()==1 && !hm_create(0));
    hm_handle *a=hm_create(HM_STUDIO), *b=hm_create(HM_PREVIEW);
    hm_view l,r,other;
    assert(a && b && !hm_hand(a,HM_LEFT,&l));
    assert(hm_sample(a,HM_TYPING,0.57,1));
    assert(hm_hand(a,HM_LEFT,&l) && hm_hand(a,HM_RIGHT,&r));
    assert(!hm_sample(a,HM_WAVE,NAN,1) && !hm_sample(a,99,0,1));
    assert(!hm_hand(a,HM_LEFT,NULL) && !hm_pose(a,HM_RIGHT,NULL,1));
    hm_pose_input pose={0};
    pose.angles[1][1]=0.7;
    assert(hm_pose(b,HM_LEFT,&pose,1) && hm_hand(b,HM_LEFT,&other));
    assert(!hm_hand(b,HM_RIGHT,&other) && other.vertex_count<l.vertex_count);
    assert(hm_hand(a,HM_LEFT,&other) && other.vertices==l.vertices);
    assert(l.joints[15]!=r.joints[15] && l.indices[1]==r.indices[2]);
    printf("%zu vertices per hand, index tip X %.2f mm\n",l.vertex_count,l.joints[21]);
    hm_destroy(a);
    hm_destroy(b);
    hm_destroy(NULL);
}
