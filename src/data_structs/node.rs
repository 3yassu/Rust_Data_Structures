use std::cmp::Ordering;
use std::ptr::NonNull;
//#[derive(Debug)]

type BinaryOption<T> = Option<Box<BinaryNode<T>>>;

pub struct BinaryNode<T>{
	entry: T,
	left: BinaryChild<T>,
	right: BinaryChild<T>,
}

type OptionNode<T> = Option<Box<Node<T>>>;

pub struct Node<T>{
	entry: T,
	next: OptionNode<T>,
}

type LinkedOption<T> = Option<NonNull<Node<T>>>;

pub struct LinkedNode<T>{
	entry: T,
	front: LinkedOption<T>,
	back: LinkedOption<T>,
}
