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
// package org.allbinary.game.resource
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs, arithmetic_overflow, overflowing_literals)]

use std::cell::RefCell;
use std::rc::Rc;
use super::*;
use crate::org::allbinary::graphics::PointFactory::PointFactory;
use crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationship;
use crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayer;
use crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationship;
use crate::org::allbinary::logic::string::StringMaker::StringMaker;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::org::allbinary::util::BasicArrayListUtil::BasicArrayListUtil;
use crate::java::lang::Exception::*;
use super::FeaturedResourceFactory::FeaturedResourceFactory;
use super::ResourceRelativeRelationshipFactoryInterface::ResourceRelativeRelationshipFactoryInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct FeaturedResourceRelativeRelationshipFactory {
    pub base: FeaturedResourceFactory,
    pub basicArrayListUtil: Option<Rc<RefCell<BasicArrayListUtil>>>,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of FeaturedResourceRelativeRelationshipFactory
impl crate::java::lang::JavaCycles::JavaTrace for FeaturedResourceRelativeRelationshipFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&self.base).java_trace_part(visit); }
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicArrayListUtil, visit);
    }
    fn java_clear(&mut self) {
        { use crate::java::lang::JavaCycles::JavaUntracedPart; crate::java::lang::JavaCycles::JavaBasePart(&mut self.base).java_clear_part(); }
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicArrayListUtil);
    }
}

pub static mut FeaturedResourceRelativeRelationshipFactory_INSTANCE: std::cell::LazyCell<Option<Rc<RefCell<FeaturedResourceRelativeRelationshipFactory>>>> = std::cell::LazyCell::new(|| FeaturedResourceRelativeRelationshipFactory::new());

impl FeaturedResourceRelativeRelationshipFactory {
    

    pub fn new_struct() -> Self {
        let mut this = Self {
            base: FeaturedResourceFactory::new_struct(),
            basicArrayListUtil: None,
        };
        this.basicArrayListUtil = BasicArrayListUtil::getInstance();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    pub fn getInstance() -> Option<Rc<RefCell<FeaturedResourceRelativeRelationshipFactory>>> {
        return unsafe { FeaturedResourceRelativeRelationshipFactory_INSTANCE.clone() }.clone();
    }
    

    // throws Exception
    pub fn getRelativeRelationshipList(&mut self, mut resource: String, mut layer: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        let mut featureReleaseList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = self.getList();
        let mut size: i32 = jcall!(self.getList()).size();
        for index in (0..size) {
            let mut featureInterface: Option<Rc<RefCell<dyn ResourceRelativeRelationshipFactoryInterface>>> = { let java_object = (jcall!(featureReleaseList).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); java_object.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } object.borrow().downcast_ref::<Option<Rc<RefCell<dyn ResourceRelativeRelationshipFactoryInterface>>>>().expect("ClassCastException").clone() }) };
            if jcall!(featureInterface).isFeature() {
                let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = jcall!(featureInterface).getResourceRelativeRelationshipList(resource.clone());
                if !match (&list, &jcall!(self.basicArrayListUtil).getImmutableInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
                    return self.duplicate(list.clone(), layer.clone());
                }
            }
        }
        panic!("{:?}", format!("{}: {:?}", "Exception", ({ let java_argument = jcall!(StringMaker::new()).append(String::from("Not available for current feature selection or Resource: ")).append(resource.clone()).toString(); java_argument })));
    }
    

    // throws Exception
    pub fn duplicate(&mut self, mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>, mut layer: Option<Rc<RefCell<dyn crate::org::allbinary::layer::AllBinaryLayer::AllBinaryLayerDyn>>>) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        let mut pointFactory: Option<Rc<RefCell<PointFactory>>> = PointFactory::getInstance();
        let mut newList: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        let mut size: i32 = jcall!(list).size();
        for index in (0..size) {
            let mut relativeRelationship: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>> = { let erased = (jcall!(list).as_BasicArrayList_mut().objectArray[(index) as usize]).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationship>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>) }) };
            jcall!(newList).add(crate::java::lang::JavaSelf::java_box_reference(RelativeLayerRelationship::new(layer.clone(), { let java_argument = jcall!(pointFactory).createXY({ let java_argument = jcall!(relativeRelationship).getX(); java_argument }, { let java_argument = jcall!(relativeRelationship).getY(); java_argument }); java_argument }, { let java_argument = jcall!(BasicArrayListUtil::getInstance()).getImmutableInstance(); java_argument }).map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::layer::relationship::RelativeLayerRelationship::RelativeLayerRelationshipDyn>>)));
        }
        return newList.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " FeaturedResourceRelativeRelationshipFactory FeaturedResourceFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactoryDyn>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value).base), crate::java::lang::JavaSelf::java_self_address(value), " FeaturedResourceRelativeRelationshipFactory FeaturedResourceFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value).base), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactoryDyn>>));
        }
        this
    }
}
impl std::ops::Deref for FeaturedResourceRelativeRelationshipFactory {
    type Target = FeaturedResourceFactory;
    fn deref(&self) -> &Self::Target { &self.base }
}
impl std::ops::DerefMut for FeaturedResourceRelativeRelationshipFactory {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.base }
}

impl crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactoryDyn for FeaturedResourceRelativeRelationshipFactory {
    fn as_FeaturedResourceFactory(&self) -> &crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactory { &self.base }
    fn as_FeaturedResourceFactory_mut(&mut self) -> &mut crate::org::allbinary::game::resource::FeaturedResourceFactory::FeaturedResourceFactory { &mut self.base }
}


