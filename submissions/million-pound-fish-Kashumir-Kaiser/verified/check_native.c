/* Independent binary32 audit; not execution of the Rust server. */
#include <assert.h>
#include <float.h>
#include <fenv.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#define GRID 400u
#define SIZE 10000.0f
#define CELL 25.0f
#define STEP 5.0f
#define DIR_LIMIT 1.125f
static uint32_t bits(float v) { uint32_t b; memcpy(&b,&v,4); return b; }
static float value(uint32_t b) { float v; memcpy(&v,&b,4); return v; }
static unsigned cell(float v) {
    unsigned q=(unsigned)(v/CELL);
    return q<GRID?q:GRID-1;
}
static float proposal(float x,float d) {
    float p=x+d*STEP;
    return p<0.0f?0.0f:p>SIZE?SIZE:p;
}
static float lower[GRID+1];
static void thresholds(void) {
    lower[0]=0.0f; lower[GRID]=INFINITY;
    for (unsigned c=1;c<GRID;++c) {
        uint32_t lo=0,hi=bits(SIZE);
        while(lo<hi) {
            uint32_t mid=lo+(hi-lo)/2;
            if(cell(value(mid))>=c) hi=mid; else lo=mid+1;
        }
        lower[c]=value(lo);
        assert(cell(lower[c])==c);
        assert(cell(value(lo-1))==c-1);
        assert(lower[c]>=c*CELL-1.0f && lower[c]<=c*CELL);
        assert(lower[c-1]<lower[c]);
    }
}
static void check_coordinate(uint32_t b) {
    float x=value(b);
    unsigned c=cell(x);
    unsigned integer=((unsigned)x)/25u;
    if(integer>=GRID) integer=GRID-1;
    unsigned located=integer;
    if(located<GRID-1 && x>=lower[located+1]) ++located;
    assert(c==located);
    assert(x>=lower[c] && x<lower[c+1]);
    assert((double)x>=(double)c*25-1.0);
    assert((double)x<=(double)(c+1)*25+1.0);
    /* RN arithmetic and clamp are monotone in direction. Check the
       two extreme directions and zero for every starting coordinate. */
    float low=proposal(x,-DIR_LIMIT), high=proposal(x,DIR_LIMIT);
    assert(proposal(x,0.0f)==x);
    assert(low<=x && x<=high);
    assert((double)x-(double)low<=6.0);
    assert((double)high-(double)x<=6.0);
}
static void check_tables(void) {
    for(unsigned y=0;y<=8;++y) for(unsigned x=0;x<=8;++x) {
        int xl=(int)x*25-27, yl=(int)y*25-27;
        int xh=(int)(x+1)*25+2, yh=(int)(y+1)*25+2;
        if(xl<0)xl=0;
        if(yl<0)yl=0;
        int lo=xl*xl+yl*yl, hi=xh*xh+yh*yh;
        assert((float)xl*xl+(float)yl*yl==(float)lo);
        assert((float)xh*xh+(float)yh*yh==(float)hi);
        assert(lo<=hi && hi<(1<<24));
    }
    assert((9*25-27)>155);
}
int main(int argc,char **argv) {
    assert(sizeof(float)==4 && FLT_RADIX==2 && FLT_MANT_DIG==24);
    assert(FLT_MAX_EXP==128 && FLT_EVAL_METHOD==0);
    assert(fegetround()==FE_TONEAREST);
    assert(bits(1.0f)==UINT32_C(0x3f800000));
    assert(value(1)>0.0f);
    thresholds(); check_tables();
    int full=argc==2 && strcmp(argv[1],"--exhaustive")==0;
    assert(argc==1 || full);
    uint32_t last=bits(SIZE), stride=full?1u:257u;
    uint64_t checked=0;
    for(uint32_t b=0;b<=last;b+=stride) {
        check_coordinate(b); ++checked;
    }
    check_coordinate(last); ++checked;
    for(unsigned c=1;c<GRID;++c) {
        uint32_t b=bits(lower[c]);
        for(int delta=-16;delta<=16;++delta) {
            check_coordinate((uint32_t)((int64_t)b+delta)); ++checked;
        }
    }
    printf("Native binary32 audit: PASS (%s, %llu coordinate checks, %u thresholds)\n",
           full?"exhaustive":"sampled",(unsigned long long)checked,GRID-1);
    return 0;
}
