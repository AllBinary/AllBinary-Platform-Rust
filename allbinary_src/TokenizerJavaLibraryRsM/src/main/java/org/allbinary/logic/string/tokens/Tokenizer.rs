//
// AllBinary Open License Version 1
// Copyright (c) 2011 AllBinary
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
// package org.allbinary.logic.string.tokens
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::TsUtil::TsUtil;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::logic::string::StringUtil::StringUtil;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::java::lang::Exception::*;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        $value.as_ref().expect("null reference").borrow_mut()
    };
}

pub struct Tokenizer {
    pub sep: String,
    pub endSep: String,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of Tokenizer
impl crate::java::lang::JavaCycles::JavaTrace for Tokenizer {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
    }
    fn java_clear(&mut self) {
    }
}


impl Tokenizer {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }
    

    pub fn new_struct(mut sep: String) -> Self {
        let mut this = Self {
            sep: String::new(),
            endSep: String::new(),
        };
        this.endSep = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        if { let left = (sep).clone(); let right = (({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field })).clone(); let mut left_units = left.encode_utf16(); let mut right_units = right.encode_utf16(); loop { match (left_units.next(), right_units.next()) { (Some(a), Some(b)) if a != b => break a as i32 - b as i32, (Some(_), Some(_)) => {}, (None, None) => break 0, _ => break left.encode_utf16().count() as i32 - right.encode_utf16().count() as i32 } } } == 0 {
            panic!("{:?}", format!("{}: {:?}", "Exception", (String::from("Sep provided is not valid"))));
        }
        this.sep = sep.clone();
        this
    }

    pub fn new(mut sep: String) -> Option<Rc<RefCell<Self>>> {
        Some(Rc::new(RefCell::new(Self::new_struct(sep))))
    }
    

    pub fn setSep(&mut self, mut sep: String) {
        self.sep = sep.clone();
    }
    

    pub fn setEndSep(&mut self, mut endSep: String) {
        self.endSep = endSep.clone();
    }
    

    pub fn getInsideSep(&mut self, mut string: String) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        let mut tokenList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        let mut index: i32 = 0;
        let mut size: i32 = (string.chars().count() as i32);
        while index < size {
            index = { let java_value = ({ let java_from = (index).max(0) as usize; string.get(java_from..).and_then(|java_rest| java_rest.find(&self.sep)).map(|index| (index + java_from) as i32).unwrap_or(-1) }).clone(); java_value };
            if index != -1 {
                let mut end: i32 = { let java_from = (index + (self.sep.chars().count() as i32)).max(0) as usize; string.get(java_from..).and_then(|java_rest| java_rest.find(&self.endSep)).map(|index| (index + java_from) as i32).unwrap_or(-1) };
                if end != -1 {
                    jcall!(tokenList).add(crate::java_into_object(string[(index + (self.sep.chars().count() as i32)) as usize..(end - ((self.endSep.chars().count() as i32) - 1)) as usize].to_string()));
                    index = { let java_value = (end + (self.endSep.chars().count() as i32)).clone(); java_value };
                } else {
                }
            } else {
                break;
            }
        }
        return tokenList.clone();
    }
    

    pub fn getTokensFromString(&mut self, mut string: String, mut tokenVector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        let mut index: i32 = 0;
        let mut end: i32 = 0;
        while index < (string.chars().count() as i32) {
            end = { let java_value = ({ let java_from = (index).max(0) as usize; string.get(java_from..).and_then(|java_rest| java_rest.find(&self.sep)).map(|index| (index + java_from) as i32).unwrap_or(-1) }).clone(); java_value };
            if end != -1 {
                jcall!(tokenVector).add(crate::java_into_object(string[(index) as usize..(end) as usize].to_string()));
                index = { let java_value = (end + (self.sep.chars().count() as i32)).clone(); java_value };
            } else {
                jcall!(tokenVector).add(crate::java_into_object(string[(index) as usize..((string.chars().count() as i32)) as usize].to_string()));
                break;
            }
        }
        return tokenVector.clone();
    }
    

    pub fn getTokens(&mut self, mut stringVector: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>) -> Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> {
        let mut tokenHashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>> = jcall!(StdUtil::getInstance()).createHashtable();
        let mut string: String = ({ let java_field = jcall!(StringUtil::getInstance()).EMPTY_STRING.clone(); java_field }).clone();
        let mut end: i32 = 0;
        let mut size: i32 = jcall!(stringVector).size();
        for index in (0..size) {
            string = { let java_value = ({ let java_object = (jcall!(stringVector).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.map(|object| object.borrow().downcast_ref::<String>().cloned().expect("ClassCastException: not a String")).unwrap_or_default() }).clone(); java_value };
            end = { let java_value = (string.find(&self.sep.clone()).map(|index| index as i32).unwrap_or(-1)).clone(); java_value };
            if end >= 0 {
                jcall!(tokenHashtable).put(crate::java_into_object(string[(0) as usize..(end) as usize].to_string()), crate::java_into_object(string[(end + 1) as usize..((string.chars().count() as i32)) as usize].to_string()));
            }
        }
        return tokenHashtable.clone();
    }
}

