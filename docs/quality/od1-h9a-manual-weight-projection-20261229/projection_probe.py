"""Test-only intersection of a synthetic weight source row and frozen R0 display oracle.

No transport, native reads, authority, user information, storage or receipt creation.
A PROJECTION_ONLY result never means permission to send, actual identity, or sync.
"""
from datetime import datetime, timedelta, timezone
from decimal import Decimal, InvalidOperation
import re

_NATIVE = {'kg': re.compile(r'[0-9]{1,6}(\.[0-9]{1,4})?'), 'g': re.compile(r'[0-9]{1,9}(\.[0-9])?')}
_COMMON = re.compile(r'(0|[1-9][0-9]{0,8})([.][0-9]{1,9})?')
_DAY = re.compile(r'[0-9]{4}-[0-9]{2}-[0-9]{2}')
_MINUTE = re.compile(r'[0-9]{2}:[0-9]{2}')
_EPOCH = datetime(1970,1,1,tzinfo=timezone.utc)

def compare(state, raw, oracle):
    if state != 'ROW_SHAPE_ONLY' or raw is None:
        return 'REVIEW_SOURCE_ROW', None
    # Keep native lexical/scale evidence; the numeric view is independent.
    value, unit, scale = raw['value'], raw['unit'], raw['scale']
    pattern = _NATIVE.get(unit)
    if not pattern or type(value) is not str or not pattern.fullmatch(value) or type(scale) is not int or len(value.partition('.')[2]) != scale:
        return 'REVIEW_NATIVE_VALUE', None
    # P1 candidate common evidence is a conservative comparison subset, not a new
    # product rule applied to existing manual data or the old R0 path.
    if not _COMMON.fullmatch(value):
        return 'REVIEW_COMMON',None
    try:
        amount=Decimal(value)/(1000 if unit=='g' else 1)
    except InvalidOperation:
        return 'REVIEW_COMMON',None
    if not (0 < amount <= Decimal('1000')):
        return 'REVIEW_COMMON',None
    day, minute, zone, offset=raw['day'],raw['time'],raw['zone'],raw['offsetMinutes']
    if type(day) is not str or type(minute) is not str or not _DAY.fullmatch(day) or not _MINUTE.fullmatch(minute) or type(offset) is not int or not -840<=offset<=840 or type(raw['instantMinute']) is not int:
        return 'REVIEW_TIME',None
    if type(zone) is not str or not 1<=len(zone)<=60 or zone not in oracle.packaged_zones() or zone=='localtime' or zone.startswith(('right/','posix/')):
        return 'REVIEW_TIME',None
    # Compare the original wall minute and explicit offset to a pinned IANA
    # instant using the actual old R0 oracle; do not invent time from savedAt.
    try:
        original=datetime.fromisoformat(day+'T'+minute)
        utc=(original-timedelta(minutes=offset)).replace(tzinfo=timezone.utc)
        delta=utc-_EPOCH
        if delta.days*1440+delta.seconds//60!=raw['instantMinute']:
            return 'REVIEW_TIME',None
        clock={'utc':utc.isoformat(timespec='milliseconds').replace('+00:00','Z'),
               'offset_min':offset,'zone':zone}
        derived=oracle.project({'kind':'weight','at':clock,'value':value,'unit':unit})
        if derived['date']!=day or set(derived)!={'date','kilograms'} or Decimal(derived['kilograms'])!=amount:
            return 'REVIEW_TIME',None
    except (oracle.Invalid,ValueError,OverflowError,TypeError,InvalidOperation):
        return 'REVIEW_TIME',None
    return 'PROJECTION_ONLY',derived
