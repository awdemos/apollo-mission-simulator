/*
 * virtualagc_shim.c — host glue between the static libyaAGC engine (from the
 * virtualagc/ submodule) and the Rust VirtualAgc wrapper.
 *
 * libyaAGC.a contains only the engine objects (agc_engine.o,
 * agc_engine_init.o, agc_utilities.o, rfopen.o, Backtrace.o).  The channel
 * API — ChannelOutput / ChannelInput / ChannelRoutine — plus a handful of
 * debug helpers are expected from whatever hosts the engine; upstream
 * provides them in SocketAPI.c (TCP DSKY client) and ringbuffer_api.c
 * (in-memory client).  We implement the in-memory pattern here so the real
 * engine I/O semantics run:
 *
 *  - ChannelOutput is called by the engine for every CPU channel write
 *    (CpuWriteIO, agc_engine.c) and every DSKY light change (UpdateDSKY).
 *    Every packet is captured into a per-state ring buffer that Rust drains
 *    (display digits / annunciators / lights path).
 *
 *  - ChannelInput is called once per engine cycle.  We pop one queued input
 *    packet and deliver it with WriteIO; a write to the DSKY keyboard channel
 *    (0o15) raises the keyboard interrupt (InterruptRequests[5]) exactly like
 *    SocketAPI.c:238-241 and ringbuffer_api.c:146-149, so the running program
 *    actually services keypresses.  We never perform unprogrammed counter
 *    increments, so we always return 0 (agc_engine.c ChannelInput contract).
 *
 *  - ChannelRoutine has nothing to do for an in-memory client
 *    (ringbuffer_api.c leaves it empty too).
 *
 * The rings live in a per-state bridge struct stashed in agc_t.agc_clientdata
 * (agc_engine.h), so multiple AGC instances (tests) never share state.
 * agc_engine_init only memsets the parity arrays, so the pointer survives
 * initialization.
 *
 * Channel semantics cross-checked against yaAGC/SocketAPI.c,
 * yaAGC/ringbuffer_api.c and yaAGC/agc_engine.c in the virtualagc submodule.
 */

#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "agc_engine.h"

/* DSKY keyboard channel; a write here raises the keyboard interrupt. */
#define CHANNEL_DSKY_KEYBOARD 015

#define AGC_BRIDGE_CAPACITY 1024

typedef struct
{
  int out_channel[AGC_BRIDGE_CAPACITY];
  int out_value[AGC_BRIDGE_CAPACITY];
  int out_head; /* index of the oldest queued packet */
  int out_count;

  int in_channel[AGC_BRIDGE_CAPACITY];
  int in_value[AGC_BRIDGE_CAPACITY];
  int in_tail; /* index of the next packet to deliver */
  int in_count;
} agc_bridge_t;

static agc_bridge_t *bridge_of(agc_t *State)
{
  return (agc_bridge_t *)State->agc_clientdata;
}

agc_t *agc_state_alloc(void)
{
  agc_t *State = (agc_t *)calloc(1, sizeof(agc_t));
  if (State == NULL)
    return NULL;

  agc_bridge_t *Bridge = (agc_bridge_t *)calloc(1, sizeof(agc_bridge_t));
  if (Bridge == NULL)
    {
      free(State);
      return NULL;
    }

  State->agc_clientdata = Bridge;
  return State;
}

void agc_state_free(agc_t *State)
{
  if (State == NULL)
    return;
  free(State->agc_clientdata);
  free(State);
}

/* Engine -> host: capture every output packet (SocketAPI.c ChannelOutput). */
void ChannelOutput(agc_t *State, int Channel, int Value)
{
  /*
   * Channel 7 is the AGC's internal output-channel-7 register: echo it back
   * into InputChannel[7] instead of queueing it (ringbuffer_api.c:82-86,
   * SocketAPI.c:114-118).
   */
  if (Channel == 7)
    {
      State->InputChannel[7] = State->OutputChannel7 = (Value & 0160);
      return;
    }

  agc_bridge_t *Bridge = bridge_of(State);
  if (Bridge == NULL)
    return;

  if (Bridge->out_count == AGC_BRIDGE_CAPACITY)
    {
      /* Ring full: drop the oldest packet, keep the freshest display data. */
      Bridge->out_head = (Bridge->out_head + 1) % AGC_BRIDGE_CAPACITY;
      Bridge->out_count--;
    }

  int tail = (Bridge->out_head + Bridge->out_count) % AGC_BRIDGE_CAPACITY;
  Bridge->out_channel[tail] = Channel;
  Bridge->out_value[tail] = Value & 077777;
  Bridge->out_count++;
}

/* Host -> engine: deliver one queued input packet per engine cycle. */
int ChannelInput(agc_t *State)
{
  agc_bridge_t *Bridge = bridge_of(State);
  if (Bridge == NULL || Bridge->in_count == 0)
    return 0;

  int Channel = Bridge->in_channel[Bridge->in_tail];
  int Value = Bridge->in_value[Bridge->in_tail];
  Bridge->in_tail = (Bridge->in_tail + 1) % AGC_BRIDGE_CAPACITY;
  Bridge->in_count--;

  WriteIO(State, Channel, Value);

  /*
   * If this is a keystroke from the DSKY, generate an interrupt request
   * (SocketAPI.c:238-241).  PRO on channel 032 needs no interrupt — the
   * engine polls InputChannel[032] itself for standby bookkeeping.
   */
  if (Channel == CHANNEL_DSKY_KEYBOARD)
    State->InterruptRequests[5] = 1;

  return 0; /* we never perform unprogrammed counter increments */
}

void ChannelRoutine(agc_t *State)
{
  (void)State; /* in-memory client: nothing to service (ringbuffer_api.c) */
}

/* Rust-side bridge API. */

/* Queue an input packet (DSKY key on 015, PRO on 032). 0 on overflow. */
int agc_bridge_queue_input(agc_t *State, int Channel, int Value)
{
  agc_bridge_t *Bridge = bridge_of(State);
  if (Bridge == NULL || Bridge->in_count == AGC_BRIDGE_CAPACITY)
    return 0;

  int head = (Bridge->in_tail + Bridge->in_count) % AGC_BRIDGE_CAPACITY;
  Bridge->in_channel[head] = Channel;
  Bridge->in_value[head] = Value & 077777;
  Bridge->in_count++;
  return 1;
}

/* Pop one output packet. Returns 1 when a packet was available. */
int agc_bridge_next_output(agc_t *State, int *Channel, int *Value)
{
  agc_bridge_t *Bridge = bridge_of(State);
  if (Bridge == NULL || Bridge->out_count == 0)
    return 0;

  *Channel = Bridge->out_channel[Bridge->out_head];
  *Value = Bridge->out_value[Bridge->out_head];
  Bridge->out_head = (Bridge->out_head + 1) % AGC_BRIDGE_CAPACITY;
  Bridge->out_count--;
  return 1;
}

/* Keyboard interrupt request pending (InterruptRequests[5], SocketAPI.c). */
int agc_bridge_keyboard_interrupt(agc_t *State)
{
  return State->InterruptRequests[5] != 0;
}

/*
 * Debug helpers referenced by the engine but not needed by this host.
 * (Signatures kept as the engine declares them; see agc_engine.h.)
 */

void BacktraceAdd(agc_t *State, int Cause)
{
  (void)State;
  (void)Cause;
}

int DbgLinearFixedAddr(int Bank, int Address)
{
  (void)Bank;
  (void)Address;
  return 0;
}

const char *DbgGetFrameNameByAddr(int Address)
{
  (void)Address;
  return "";
}

const char *SourcePathName = "";

const char *NormalizeSourceName(const char *Name)
{
  return Name;
}

int ResolveLineAGC(int Address, char *Line, int *Page, int *LineNumber)
{
  (void)Address;
  (void)Line;
  (void)Page;
  (void)LineNumber;
  return 0;
}

void ShiftToDeda(agc_t *State, int Data)
{
  (void)State;
  (void)Data;
}

void RequestRadarData(agc_t *State)
{
  (void)State;
}