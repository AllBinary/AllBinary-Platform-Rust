// Generated Code Do Not Modify
// package org.allbinary.util
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::jsinterop::annotations::JsType;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::string::CommonLabels::CommonLabels;
use crate::org::allbinary::string::CommonSeps::CommonSeps;
use crate::jsinterop::annotations::JsMethod;
use crate::jsinterop::annotations::JsConstructor;
use crate::jsinterop::annotations::JsProperty;
use super::ArrayUtil::ArrayUtil;
use super::BasicArrayListS::BasicArrayListS;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

//This is a very fast and simple resizable list.
pub struct BasicArrayList {
    pub arrayUtil: Option<Rc<RefCell<ArrayUtil>>>,
    pub objectArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>>,
    pub currentIndex: i32,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of BasicArrayList
impl crate::java::lang::JavaCycles::JavaTrace for BasicArrayList {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.arrayUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.objectArray, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.arrayUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.objectArray);
    }
}

pub static BasicArrayList_SIZE: crate::JavaStatic<String> = crate::JavaStatic::new(|| String::from(", Size: "));

impl BasicArrayList {
    

    pub fn new_struct(mut objectArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>>) -> Self {
        let mut this = Self {
            arrayUtil: None,
            objectArray: Vec::new(),
            currentIndex: 0,
        };
        this.arrayUtil = ArrayUtil::getInstance();
        this.currentIndex = 0;
        this.objectArray = objectArray.clone();
        this
    }

    pub fn new(mut objectArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>>) -> Option<Rc<RefCell<Self>>> {
        Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct(objectArray))))
    }
    

    pub fn addAt(&mut self, mut index: i32, mut element: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) {
        if index > self.currentIndex || index < 0 {
            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            jcall!(stringBuffer).append(({ let java_field = jcall!(CommonLabels::getInstance()).INDEX_LABEL.clone(); java_field }).clone());
            jcall!(stringBuffer).appendint(index.clone());
            jcall!(stringBuffer).append(BasicArrayList_SIZE.with(Clone::clone).clone());
            jcall!(stringBuffer).appendint(self.currentIndex.clone());
            panic!("{:?}", format!("{}: {:?}", "IndexOutOfBoundsException", ({ let java_argument = jcall!(stringBuffer).toString(); java_argument })));
        }
        { let java_arguments = (self.currentIndex + 1,); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::ensureCapacity(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        
                { let java_copy_source = self.objectArray[(index) as usize..(index + self.currentIndex - index) as usize].to_vec(); let java_copy_start = (index + 1) as usize; let java_copy_end = java_copy_start + java_copy_source.len(); self.objectArray[java_copy_start..java_copy_end].clone_from_slice(&java_copy_source); };
        { let java_index = (index) as usize; self.objectArray[java_index] = element.clone(); };
        self.currentIndex += 1;
    }
    

    pub fn add(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> bool {
        { let java_arguments = (self.currentIndex + 1,); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::ensureCapacity(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        { let java_index = ({ let value = self.currentIndex; self.currentIndex += 1; value }) as usize; self.objectArray[java_index] = anyType.clone(); };
        return true;
    }
    

    pub fn removeAt(&mut self, mut index: i32) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> {
        if index >= self.currentIndex {
            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            jcall!(stringBuffer).append(({ let java_field = jcall!(CommonLabels::getInstance()).INDEX_LABEL.clone(); java_field }).clone());
            jcall!(stringBuffer).appendint(index.clone());
            jcall!(stringBuffer).append(BasicArrayList_SIZE.with(Clone::clone).clone());
            jcall!(stringBuffer).appendint(self.currentIndex.clone());
            panic!("{:?}", format!("{}: {:?}", "IndexOutOfBoundsException", ({ let java_argument = jcall!(stringBuffer).toString(); java_argument })));
        }
        let mut oldValue: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = self.objectArray[(index) as usize].clone();
        let mut numMoved: i32 = self.currentIndex - index - 1;
        if numMoved > 0 {
            
                { let java_copy_source = self.objectArray[(index + 1) as usize..(index + 1 + numMoved) as usize].to_vec(); let java_copy_start = (index) as usize; let java_copy_end = java_copy_start + java_copy_source.len(); self.objectArray[java_copy_start..java_copy_end].clone_from_slice(&java_copy_source); };
        }
        { let java_index = ({ self.currentIndex -= 1; self.currentIndex }) as usize; self.objectArray[java_index] = None; };
        return oldValue.clone();
    }
    

    pub fn remove(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> bool {
        if crate::java::lang::JavaSelf::java_is_null(&(anyType)) {
            for index in (0..self.currentIndex) {
                if crate::java::lang::JavaSelf::java_is_null(&(self.objectArray[(index) as usize])) {
                    let mut numMoved: i32 = self.currentIndex - index - 1;
                    if numMoved > 0 {
                        
                { let java_copy_source = self.objectArray[(index + 1) as usize..(index + 1 + numMoved) as usize].to_vec(); let java_copy_start = (index) as usize; let java_copy_end = java_copy_start + java_copy_source.len(); self.objectArray[java_copy_start..java_copy_end].clone_from_slice(&java_copy_source); };
                    }
                    { let java_index = ({ self.currentIndex -= 1; self.currentIndex }) as usize; self.objectArray[java_index] = None; };
                    return true;
                }
            }
        } else {
            for index in (0..self.currentIndex) {
                if match (&anyType, &self.objectArray[(index) as usize]) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } || { let java_receiver = (anyType).clone(); let java_argument: crate::JavaObject = crate::java_into_object(self.objectArray[(index) as usize].clone()); assert!(java_receiver.is_some(), "NullPointerException"); crate::java_object_equals(&java_receiver, &java_argument) } {
                    let mut numMoved: i32 = self.currentIndex - index - 1;
                    if numMoved > 0 {
                        
                { let java_copy_source = self.objectArray[(index + 1) as usize..(index + 1 + numMoved) as usize].to_vec(); let java_copy_start = (index) as usize; let java_copy_end = java_copy_start + java_copy_source.len(); self.objectArray[java_copy_start..java_copy_end].clone_from_slice(&java_copy_source); };
                    }
                    { let java_index = ({ self.currentIndex -= 1; self.currentIndex }) as usize; self.objectArray[java_index] = None; };
                    return true;
                }
            }
        }
        return false;
    }
    

    pub fn removeAll2(&mut self, mut list: Option<Rc<RefCell<dyn BasicArrayListDyn>>>) -> bool {
        let mut result: bool = true;
        let mut size: i32 = jcall!(list).size();
        for index in (0..size) {
            if { let java_arguments = ({ let java_argument = crate::java_into_object(jcall!(list).get(index.clone())); java_argument },); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::remove(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) } {
            } else {
                result = false;
            }
        }
        return result.clone();
    }
    

    pub fn addAll2(&mut self, mut list: Option<Rc<RefCell<dyn BasicArrayListDyn>>>) -> bool {
        { let java_arguments = (self.currentIndex + ({ let java_field = jcall!(list).as_BasicArrayList_mut().currentIndex.clone(); java_field }),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::ensureCapacity(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        let mut listSize: i32 = ({ let java_field = jcall!(list).as_BasicArrayList_mut().currentIndex.clone(); java_field }).clone();
        for index in (0..listSize) {
            { let java_index = ({ let value = self.currentIndex; self.currentIndex += 1; value }) as usize; self.objectArray[java_index] = { let java_value = (jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_value }.clone(); };
        }
        return true;
    }
    

    pub fn addAllList(&mut self, mut list: Option<Rc<RefCell<dyn BasicArrayListDyn>>>) -> bool {
        let mut newObjectArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> = jcall!(list).toArray();
        return { let java_arguments = (newObjectArray.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::addAll(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    pub fn addAll(&mut self, mut newObjectArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>>) -> bool {
        let mut numSize: i32 = (newObjectArray.len() as i32).clone();
        { let java_arguments = (self.currentIndex + numSize,); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::ensureCapacity(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        
                { let java_copy_source = newObjectArray[(0) as usize..(0 + numSize) as usize].to_vec(); let java_copy_start = (self.currentIndex) as usize; let java_copy_end = java_copy_start + java_copy_source.len(); self.objectArray[java_copy_start..java_copy_end].clone_from_slice(&java_copy_source); };
        self.currentIndex += numSize.clone();
        return numSize != 0;
    }
    

    pub fn ensureCapacity(&mut self, mut minSize: i32) {
        let mut oldCapacity: i32 = (self.objectArray.len() as i32).clone();
        if minSize > oldCapacity {
            let mut newCapacity: i32 = ((oldCapacity * 3) >> 1) + 1;
            if newCapacity < minSize {
                newCapacity = minSize.clone();
            }
            self.objectArray = { let java_value = (jcall!(self.arrayUtil).copyOf(self.objectArray.clone(), newCapacity.clone())).clone(); java_value };
        }
    }
    

    pub fn trimToSize(&mut self) {
        let mut oldCapacity: i32 = (self.objectArray.len() as i32).clone();
        if self.currentIndex < oldCapacity {
            self.objectArray = { let java_value = (jcall!(self.arrayUtil).copyOf(self.objectArray.clone(), self.currentIndex.clone())).clone(); java_value };
        }
    }
    

    pub fn indexOf(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> i32 {
        if crate::java::lang::JavaSelf::java_is_null(&(anyType)) {
            for i in (0..self.currentIndex) {
                if crate::java::lang::JavaSelf::java_is_null(&(self.objectArray[(i) as usize])) {
                    return i.clone();
                }
            }
        } else {
            for i in (0..self.currentIndex) {
                if { let java_receiver = (anyType).clone(); let java_argument: crate::JavaObject = crate::java_into_object(self.objectArray[(i) as usize].clone()); assert!(java_receiver.is_some(), "NullPointerException"); crate::java_object_equals(&java_receiver, &java_argument) } {
                    return i.clone();
                }
            }
        }
        return -1;
    }
    

    pub fn lastIndexOf(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> i32 {
        if crate::java::lang::JavaSelf::java_is_null(&(anyType)) {
            for i in (0..=self.currentIndex - 1).rev() {
                if crate::java::lang::JavaSelf::java_is_null(&(self.objectArray[(i) as usize])) {
                    return i.clone();
                }
            }
        } else {
            for i in (0..=self.currentIndex - 1).rev() {
                if { let java_receiver = (anyType).clone(); let java_argument: crate::JavaObject = crate::java_into_object(self.objectArray[(i) as usize].clone()); assert!(java_receiver.is_some(), "NullPointerException"); crate::java_object_equals(&java_receiver, &java_argument) } {
                    return i.clone();
                }
            }
        }
        return -1;
    }
    

    pub fn get(&mut self, mut index: i32) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> {
        if index >= self.currentIndex {
            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            jcall!(stringBuffer).append(({ let java_field = jcall!(CommonLabels::getInstance()).INDEX_LABEL.clone(); java_field }).clone());
            jcall!(stringBuffer).appendint(index.clone());
            jcall!(stringBuffer).append(BasicArrayList_SIZE.with(Clone::clone).clone());
            jcall!(stringBuffer).appendint(self.currentIndex.clone());
            panic!("{:?}", format!("{}: {:?}", "IndexOutOfBoundsException", ({ let java_argument = jcall!(stringBuffer).toString(); java_argument })));
        }
        return self.objectArray[(index) as usize].clone();
    }
    

    pub fn set(&mut self, mut index: i32, mut element: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> {
        if index >= self.currentIndex {
            let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
            jcall!(stringBuffer).append(({ let java_field = jcall!(CommonLabels::getInstance()).INDEX_LABEL.clone(); java_field }).clone());
            jcall!(stringBuffer).appendint(index.clone());
            jcall!(stringBuffer).append(BasicArrayList_SIZE.with(Clone::clone).clone());
            jcall!(stringBuffer).appendint(self.currentIndex.clone());
            panic!("{:?}", format!("{}: {:?}", "IndexOutOfBoundsException", ({ let java_argument = jcall!(stringBuffer).toString(); java_argument })));
        }
        let mut oldValue: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = self.objectArray[(index) as usize].clone();
        { let java_index = (index) as usize; self.objectArray[java_index] = element.clone(); };
        return oldValue.clone();
    }
    

    pub fn clear(&mut self) {
        for i in (0..self.currentIndex) {
            { let java_index = (i) as usize; self.objectArray[java_index] = None; };
        }
        self.currentIndex = 0;
    }
    

    pub fn size(&mut self) -> i32 {
        return self.currentIndex.clone();
    }
    

    pub fn isEmpty(&mut self) -> bool {
        return self.currentIndex == 0;
    }
    

    pub fn contains(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> bool {
        return { let java_arguments = (anyType.clone(),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::indexOf(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) } >= 0;
    }
    

    pub fn toArray(&mut self) -> Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> {
        return jcall!(self.arrayUtil).copyOf(self.objectArray.clone(), self.currentIndex.clone());
    }
    

    pub fn toArrayType(&mut self, mut objectArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>>) -> Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> {
        if (objectArray.len() as i32) < self.currentIndex {
            return { let java_receiver = self.arrayUtil.clone(); let java_arguments = (self.objectArray.clone(), self.currentIndex.clone(), { let java_argument = std::any::type_name_of_val(&objectArray); java_argument },); let java_result = jcall!(java_receiver).copyOfType(java_arguments.0, java_arguments.1, java_arguments.2); java_result };
        }
        
                { let java_copy_source = self.objectArray[(0) as usize..(0 + self.currentIndex) as usize].to_vec(); let java_copy_start = (0) as usize; let java_copy_end = java_copy_start + java_copy_source.len(); objectArray[java_copy_start..java_copy_end].clone_from_slice(&java_copy_source); };
        if (objectArray.len() as i32) > self.currentIndex {
            objectArray[(self.currentIndex) as usize] = None;
        }
        return objectArray.clone();
    }
    

    pub fn clone(&mut self) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> {
        let mut size: i32 = { let java_arguments = (); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::size(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self)) };
        let mut list: Option<Rc<RefCell<dyn BasicArrayListDyn>>> = BasicArrayListS::new(size.clone()).map(|reference| reference as Rc<RefCell<dyn BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn BasicArrayListDyn>>);
        let mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = None;
        for index in (0..size) {
            anyType = { let java_value = (self.objectArray[(index) as usize]).clone(); java_value }.clone();
            jcall!(list).add(anyType.clone());
        }
        return (|java_value: Option<Rc<RefCell<_>>>| java_value.map(|reference| Rc::new(RefCell::new(Box::new(Some(reference)) as Box<dyn std::any::Any>))))(list.clone());
    }
    

    pub fn toString(&mut self) -> String {
        let mut COMMA_SEP: String = ({ let java_field = jcall!(CommonSeps::getInstance()).COMMA_SEP.clone(); java_field }).clone();
        let mut stringBuffer: Option<Rc<RefCell<StringMaker>>> = StringMaker::new();
        for index in (0..self.currentIndex) {
            jcall!(stringBuffer).append({ let java_argument = { let java_object = (self.objectArray[(index) as usize]).clone(); let value = jcall!(java_object); let value = value.as_ref(); if let Some(text) = value.downcast_ref::<String>() { text.clone() } else if let Some(number) = value.downcast_ref::<i32>() { number.to_string() } else if let Some(number) = value.downcast_ref::<i64>() { number.to_string() } else if let Some(number) = value.downcast_ref::<f64>() { number.to_string() } else if let Some(number) = value.downcast_ref::<f32>() { number.to_string() } else { format!("{:?}", value.type_id()) } }; java_argument });
            jcall!(stringBuffer).append(COMMA_SEP.clone());
        }
        return jcall!(stringBuffer).toString();
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            arrayUtil: None,
            objectArray: Vec::new(),
            currentIndex: 0,
        }
    }
}
pub trait BasicArrayListDyn: std::any::Any {
    fn as_BasicArrayList(&self) -> &BasicArrayList;
    fn as_BasicArrayList_mut(&mut self) -> &mut BasicArrayList;
    fn addAt(&mut self, mut index: i32, mut element: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) { BasicArrayList::addAt(self.as_BasicArrayList_mut(), index, element) }
    fn add(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> bool { BasicArrayList::add(self.as_BasicArrayList_mut(), anyType) }
    fn removeAt(&mut self, mut index: i32) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> { BasicArrayList::removeAt(self.as_BasicArrayList_mut(), index) }
    fn remove(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> bool { BasicArrayList::remove(self.as_BasicArrayList_mut(), anyType) }
    fn removeAll2(&mut self, mut list: Option<Rc<RefCell<dyn BasicArrayListDyn>>>) -> bool { BasicArrayList::removeAll2(self.as_BasicArrayList_mut(), list) }
    fn addAll2(&mut self, mut list: Option<Rc<RefCell<dyn BasicArrayListDyn>>>) -> bool { BasicArrayList::addAll2(self.as_BasicArrayList_mut(), list) }
    fn addAllList(&mut self, mut list: Option<Rc<RefCell<dyn BasicArrayListDyn>>>) -> bool { BasicArrayList::addAllList(self.as_BasicArrayList_mut(), list) }
    fn addAll(&mut self, mut newObjectArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>>) -> bool { BasicArrayList::addAll(self.as_BasicArrayList_mut(), newObjectArray) }
    fn ensureCapacity(&mut self, mut minSize: i32) { BasicArrayList::ensureCapacity(self.as_BasicArrayList_mut(), minSize) }
    fn trimToSize(&mut self) { BasicArrayList::trimToSize(self.as_BasicArrayList_mut()) }
    fn indexOf(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> i32 { BasicArrayList::indexOf(self.as_BasicArrayList_mut(), anyType) }
    fn lastIndexOf(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> i32 { BasicArrayList::lastIndexOf(self.as_BasicArrayList_mut(), anyType) }
    fn get(&mut self, mut index: i32) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> { BasicArrayList::get(self.as_BasicArrayList_mut(), index) }
    fn set(&mut self, mut index: i32, mut element: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> { BasicArrayList::set(self.as_BasicArrayList_mut(), index, element) }
    fn clear(&mut self) { BasicArrayList::clear(self.as_BasicArrayList_mut()) }
    fn size(&mut self) -> i32 { BasicArrayList::size(self.as_BasicArrayList_mut()) }
    fn isEmpty(&mut self) -> bool { BasicArrayList::isEmpty(self.as_BasicArrayList_mut()) }
    fn contains(&mut self, mut anyType: Option<Rc<RefCell<Box<dyn std::any::Any>>>>) -> bool { BasicArrayList::contains(self.as_BasicArrayList_mut(), anyType) }
    fn toArray(&mut self) -> Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> { BasicArrayList::toArray(self.as_BasicArrayList_mut()) }
    fn toArrayType(&mut self, mut objectArray: Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>>) -> Vec<Option<Rc<RefCell<Box<dyn std::any::Any>>>>> { BasicArrayList::toArrayType(self.as_BasicArrayList_mut(), objectArray) }
    fn clone(&mut self) -> Option<Rc<RefCell<Box<dyn std::any::Any>>>> { BasicArrayList::clone(self.as_BasicArrayList_mut()) }
    fn toString(&mut self) -> String { BasicArrayList::toString(self.as_BasicArrayList_mut()) }
}
impl BasicArrayListDyn for BasicArrayList {
    fn as_BasicArrayList(&self) -> &BasicArrayList { self }
    fn as_BasicArrayList_mut(&mut self) -> &mut BasicArrayList { self }
}


