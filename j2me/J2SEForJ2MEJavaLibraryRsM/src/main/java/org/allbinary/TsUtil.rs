// 
// AllBinary Open License Version 1 
// Copyright (c) 2025 AllBinary 
//  
// By agreeing to this license you and any business entity you represent are 
// legally bound to the AllBinary Open License Version 1 legal agreement. 
//  
// You may obtain the AllBinary Open License Version 1 legal agreement from 
// AllBinary or the root directory of AllBinary's AllBinary Platform repository. 
//  
// Created By: Travis Berthelot 
//   
// Generated Code Do Not Modify
// package org.allbinary
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::javax::microedition::lcdui::Displayable::Displayable;
use crate::javax::microedition::lcdui::Form::Form;
use crate::javax::microedition::rms::InvalidRecordIDException::InvalidRecordIDException;
use crate::javax::microedition::rms::RecordStore::RecordStore;
use crate::javax::microedition::rms::RecordStoreException::RecordStoreException;
use crate::javax::microedition::rms::RecordStoreNotOpenException::RecordStoreNotOpenException;
use crate::org::allbinary::logic::NullUtil::NullUtil;
use crate::java::lang::ClassLoader::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

fn java_string_hash(text: &str) -> i32 {
    text.chars().fold(0i32, |hash, character| hash.wrapping_mul(31).wrapping_add(character as i32))
}

//J2SE
pub struct TsUtil {
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of TsUtil
impl crate::java::lang::JavaCycles::JavaTrace for TsUtil {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}

pub static TsUtil_instance: crate::JavaStatic<Option<Rc<RefCell<TsUtil>>>> = crate::JavaStatic::new(|| TsUtil::new());

impl TsUtil {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
        };
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct())))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<TsUtil>>> {
        return TsUtil_instance.with(Clone::clone).clone();
    }
    

    pub fn longBitsToDouble(&mut self, mut bits: i64) -> f64 {
        return f64::from_bits((bits.clone()) as u64);
    }
    

    pub fn intBitsToFloat(&mut self, mut bits: i32) -> f32 {
        return f32::from_bits((bits.clone()) as u32);
    }
    

    pub fn hashCode(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> i32 {
        return (Rc::as_ptr(anyType.as_ref().expect("null reference")) as usize as i32);
    }
    

    // throws InterruptedException
    pub fn waitFor(&mut self, mut any: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut timeoutMillis: i64) {
        let mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = (any).clone();
        std::thread::sleep(std::time::Duration::from_millis((timeoutMillis.clone()) as u64));
    }
    

    // throws RecordStoreNotOpenException, InvalidRecordIDException, RecordStoreException
    pub fn getRecord(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut recordId: i32) -> Vec<i8> {
        let mut recordStore: Option<Rc<RefCell<dyn crate::javax::microedition::rms::RecordStore::RecordStoreDyn>>> = { let erased = (anyType).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::javax::microedition::rms::RecordStore::RecordStoreDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::javax::microedition::rms::RecordStore::RecordStore>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::javax::microedition::rms::RecordStore::RecordStoreDyn>>) }) };
        let mut data: Vec<i8> = Vec::new();
        { // synchronized (self)
            data = { let java_value = (vec![0; (jcall!(recordStore).getRecordSize(recordId.clone())) as usize]).clone(); java_value };
            { let bytes = jcall!(recordStore).getRecord(recordId); let offset = (0) as usize; data[offset..offset + bytes.len()].copy_from_slice(&bytes); bytes.len() as i32 };
        }
        return (if (data.len() as i32) < 1 { ({ let java_field = jcall!(NullUtil::getInstance()).NULL_BYTE_ARRAY.clone(); java_field }).clone() } else { data.clone() });
    }
    

    pub fn compareTo(&mut self, mut a: String, mut b: String) -> i32 {
        return (a.cmp(&b.clone()) as i32);
    }
    

    pub fn equalIgnoreCase(&mut self, mut a: String, mut b: String) -> bool {
        return a.eq_ignore_ascii_case(&b.clone());
    }
    

    pub fn equalsNotstring(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>, mut object2: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> bool {
        return { let java_receiver = (anyType).clone(); let java_argument: crate::JavaObject = crate::java_into_object(object2.clone()); assert!(java_receiver.is_some(), "NullPointerException"); crate::java_object_equals(&java_receiver, &java_argument) };
    }
    

    pub fn getClassClassLoader(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<ClassLoader>>> {
        return crate::java::lang::ClassLoader::ClassLoader::getSystemClassLoader();
    }
    

    pub fn toNumberFromChar(&mut self, mut value: char) -> i32 {
        return ((value) as i32);
    }
    

    pub fn toNumber(&mut self, mut value: i32) -> i32 {
        return value.clone();
    }
    

    pub fn getByteArray(&mut self, mut string: String) -> Vec<i8> {
        return string.bytes().map(|value| value as i8).collect::<Vec<i8>>();
    }
    

    pub fn isItemListener(&mut self, mut owner: Option<Rc<RefCell<dyn crate::javax::microedition::lcdui::Displayable::DisplayableDyn>>>) -> bool {
        if crate::java::lang::JavaSelf::java_interface_cast::<dyn crate::javax::microedition::lcdui::Form::FormDyn, _>(&(owner)).is_some() {
            return true;
        } else {
            return false;
        }
    }
    

    pub fn gc(&mut self) {
        ();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
        }
    }
}

