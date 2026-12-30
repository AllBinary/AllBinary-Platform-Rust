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
use crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationship;
use crate::org::allbinary::logic::StdUtil::StdUtil;
use crate::org::allbinary::util::ABHashtable::ABHashtable;
use crate::org::allbinary::util::BasicArrayList::BasicArrayList;
use crate::org::allbinary::util::BasicArrayListD::BasicArrayListD;
use crate::org::allbinary::util::BasicArrayListUtil::BasicArrayListUtil;
use crate::java::lang::Exception::*;
use super::ResourceRelativeRelationshipFactoryInterface::ResourceRelativeRelationshipFactoryInterface;

// Borrows the object of a Java reference
macro_rules! jcall {
    ($value:expr) => {
        { #[cfg(allbinary_desktop)] { unsafe { &mut *$value.as_ref().expect("null reference").as_ptr() } } #[cfg(not(allbinary_desktop))] { $value.as_ref().expect("null reference").borrow_mut() } }
    };
}

pub struct ResourceRelativeRelationshipFactory {
    pub basicArrayListUtil: Option<Rc<RefCell<BasicArrayListUtil>>>,
    pub hashtable: Option<Rc<RefCell<ABHashtable<crate::JavaObject, crate::JavaObject>>>>,
    pub initialized: bool,
}
// Java garbage collection of cycles (java/lang/JavaCycles.rs): the references of ResourceRelativeRelationshipFactory
impl crate::java::lang::JavaCycles::JavaTrace for ResourceRelativeRelationshipFactory {
    fn java_trace(&self, visit: &mut dyn FnMut(usize)) {
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.basicArrayListUtil, visit);
        crate::java::lang::JavaCycles::JavaField::java_trace_field(&self.hashtable, visit);
    }
    fn java_clear(&mut self) {
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.basicArrayListUtil);
        crate::java::lang::JavaCycles::JavaField::java_clear_field(&mut self.hashtable);
    }
}

impl ResourceRelativeRelationshipFactoryInterface for ResourceRelativeRelationshipFactory {
    fn getResourceRelativeRelationshipList(&mut self, mut resource: String) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> { Self::getResourceRelativeRelationshipList(self, resource) }
    fn addResourceRelativeRelationship(&mut self, mut resource: String, mut hardPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>>) { Self::addResourceRelativeRelationship(self, resource, hardPoint) }
}
impl crate::org::allbinary::game::configuration::feature::GameFeatureControlledInterface::GameFeatureControlledInterface for ResourceRelativeRelationshipFactory {
    fn init(&mut self, mut level: i32) { Self::init(self, level) }
    fn isFeature(&mut self) -> bool { Self::isFeature(self) }
    fn isLoadingLevel(&mut self, mut level: i32) -> bool { Self::isLoadingLevel(self, level) }
}

impl ResourceRelativeRelationshipFactory {

    pub fn toString(&mut self) -> String {
        String::from(std::any::type_name::<Self>())
    }

    pub fn new_struct() -> Self {
        let mut this = Self {
            basicArrayListUtil: None,
            hashtable: None,
            initialized: false,
        };
        this.basicArrayListUtil = BasicArrayListUtil::getInstance();
        this.hashtable = jcall!(StdUtil::getInstance()).createHashtable();
        this
    }

    pub fn new() -> Option<Rc<RefCell<Self>>> {
        Self::java_self_new(Some(crate::java::lang::JavaCycles::java_new(RefCell::new(Self::new_struct()))))
    }
    

    // throws Exception
    pub fn init(&mut self, mut level: i32) {
        { let java_arguments = (true,); crate::org::allbinary::game::resource::ResourceRelativeRelationshipFactory::ResourceRelativeRelationshipFactoryDyn::setInitialized(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::resource::ResourceRelativeRelationshipFactory::ResourceRelativeRelationshipFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
    }
    

    // throws Exception
    pub fn getResourceRelativeRelationshipList(&mut self, mut resource: String) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> {
        let mut listCanBeNull: Option<Rc<RefCell<Box<dyn std::any::Any>>>> = jcall!(self.hashtable).get(crate::java_into_object(resource.clone()));
        if crate::java::lang::JavaSelf::java_is_null(&(listCanBeNull)) {
            return jcall!(self.basicArrayListUtil).getImmutableInstance();
        }
        return { let erased = (listCanBeNull).clone(); erased.as_ref().and_then(|object| { if let Some(view) = crate::java::lang::JavaSelf::java_unbox_reference(object) { return Some(view); } let boxed = object.borrow(); if let Some(view) = boxed.downcast_ref::<Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>>>() { return view.clone(); } boxed.downcast_ref::<Option<Rc<RefCell<crate::org::allbinary::util::BasicArrayList::BasicArrayList>>>>().expect("ClassCastException").clone().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>) }) };
    }
    

    // throws Exception
    pub fn addResourceRelativeRelationship(&mut self, mut resource: String, mut hardPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>>) {
        let mut list: Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> = { let java_arguments = (resource.clone(),); crate::org::allbinary::game::resource::ResourceRelativeRelationshipFactory::ResourceRelativeRelationshipFactoryDyn::getResourceRelativeRelationshipList(crate::java::lang::JavaSelf::java_self_dyn::<dyn crate::org::allbinary::game::resource::ResourceRelativeRelationshipFactory::ResourceRelativeRelationshipFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&*self), self), java_arguments.0) };
        if match (&list, &jcall!(self.basicArrayListUtil).getImmutableInstance()) { (Some(left), Some(right)) => std::ptr::addr_eq(Rc::as_ptr(left), Rc::as_ptr(right)), (None, None) => true, _ => false } {
            list = BasicArrayListD::new().map(|reference| reference as Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>);
        }
        { let java_arguments = (crate::java::lang::JavaSelf::java_box_reference(hardPoint.clone()),); crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn::add(jcall!(list), java_arguments.0) };
        jcall!(self.hashtable).put(crate::java_into_object(resource.clone()), crate::java::lang::JavaSelf::java_box_reference(list.clone()));
    }
    

    pub fn isLoadingLevel(&mut self, mut level: i32) -> bool {
        return false;
    }
    

    pub fn isFeature(&mut self) -> bool {
        return false;
    }
    

    pub fn setInitialized(&mut self, mut initialized: bool) {
        self.initialized = initialized.clone();
    }
    

    pub fn isInitialized(&mut self) -> bool {
        return self.initialized.clone();
    }

    // Java this of the methods of a new object (java/lang/JavaSelf.rs)
    pub fn java_self_new(this: Option<Rc<RefCell<Self>>>) -> Option<Rc<RefCell<Self>>> {
        if let Some(reference) = &this {
            let value: &Self = unsafe { &*reference.as_ptr() };
            crate::java::lang::JavaSelf::java_self_register::<Self>(crate::java::lang::JavaSelf::java_self_address(value), reference);
            crate::java::lang::JavaSelf::java_self_register::<dyn ResourceRelativeRelationshipFactoryInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn ResourceRelativeRelationshipFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::configuration::feature::GameFeatureControlledInterface::GameFeatureControlledInterface>(crate::java::lang::JavaSelf::java_self_address(value), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::configuration::feature::GameFeatureControlledInterface::GameFeatureControlledInterface>>));
            crate::java::lang::JavaSelf::java_interface_register(&Some(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::resource::ResourceRelativeRelationshipFactoryInterface::ResourceRelativeRelationshipFactoryInterface>>));
            crate::java::lang::JavaSelf::java_self_chain_register(crate::java::lang::JavaSelf::java_self_address(&(*value)), crate::java::lang::JavaSelf::java_self_address(value), " ResourceRelativeRelationshipFactory ");
            crate::java::lang::JavaSelf::java_self_register::<dyn crate::org::allbinary::game::resource::ResourceRelativeRelationshipFactory::ResourceRelativeRelationshipFactoryDyn>(crate::java::lang::JavaSelf::java_self_address(&(*value)), &(reference.clone() as Rc<RefCell<dyn crate::org::allbinary::game::resource::ResourceRelativeRelationshipFactory::ResourceRelativeRelationshipFactoryDyn>>));
        }
        this
    }

    // The object before its constructor runs (two-phase construction, see new)
    pub fn default_struct() -> Self {
        Self {
            basicArrayListUtil: None,
            hashtable: None,
            initialized: false,
        }
    }
}
pub trait ResourceRelativeRelationshipFactoryDyn: std::any::Any {
    fn as_ResourceRelativeRelationshipFactory(&self) -> &ResourceRelativeRelationshipFactory;
    fn as_ResourceRelativeRelationshipFactory_mut(&mut self) -> &mut ResourceRelativeRelationshipFactory;
    fn init(&mut self, mut level: i32) { ResourceRelativeRelationshipFactory::init(self.as_ResourceRelativeRelationshipFactory_mut(), level) }
    fn getResourceRelativeRelationshipList(&mut self, mut resource: String) -> Option<Rc<RefCell<dyn crate::org::allbinary::util::BasicArrayList::BasicArrayListDyn>>> { ResourceRelativeRelationshipFactory::getResourceRelativeRelationshipList(self.as_ResourceRelativeRelationshipFactory_mut(), resource) }
    fn addResourceRelativeRelationship(&mut self, mut resource: String, mut hardPoint: Option<Rc<RefCell<dyn crate::org::allbinary::graphics::RelativeRelationship::RelativeRelationshipDyn>>>) { ResourceRelativeRelationshipFactory::addResourceRelativeRelationship(self.as_ResourceRelativeRelationshipFactory_mut(), resource, hardPoint) }
    fn isLoadingLevel(&mut self, mut level: i32) -> bool { ResourceRelativeRelationshipFactory::isLoadingLevel(self.as_ResourceRelativeRelationshipFactory_mut(), level) }
    fn isFeature(&mut self) -> bool { ResourceRelativeRelationshipFactory::isFeature(self.as_ResourceRelativeRelationshipFactory_mut()) }
    fn setInitialized(&mut self, mut initialized: bool) { ResourceRelativeRelationshipFactory::setInitialized(self.as_ResourceRelativeRelationshipFactory_mut(), initialized) }
    fn isInitialized(&mut self) -> bool { ResourceRelativeRelationshipFactory::isInitialized(self.as_ResourceRelativeRelationshipFactory_mut()) }
}
impl ResourceRelativeRelationshipFactoryDyn for ResourceRelativeRelationshipFactory {
    fn as_ResourceRelativeRelationshipFactory(&self) -> &ResourceRelativeRelationshipFactory { self }
    fn as_ResourceRelativeRelationshipFactory_mut(&mut self) -> &mut ResourceRelativeRelationshipFactory { self }
}


